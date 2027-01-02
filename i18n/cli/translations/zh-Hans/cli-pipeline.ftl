journal.cli.backup.config.canonical.recovery.characters = 规范恢复密钥包含无效的 { $Crockford } 字符

journal.cli.backup.config.canonical.recovery.length = 规范恢复密钥必须恰好是 64 个字符

journal.cli.backup.config.entropy = 无法生成备份密钥。

journal.cli.backup.config.hosted.delete = 无法删除为加密备份保存的详细信息。

journal.cli.backup.config.hosted.read = 无法读取为加密备份保存的详细信息。

journal.cli.backup.config.hosted.write = 无法保存加密备份的详细信息。

journal.cli.backup.config.invalid.destination.shape = 备份目的地必须是 { $JSON } 对象

journal.cli.backup.config.invalid.mode = 备份模式必须是 { $byo } 或 { $operated }

journal.cli.backup.config.invalid.offload.bytes = 备份移出本机的字节值必须是正整数或 null

journal.cli.backup.config.invalid.offload.enabled = 备份移出本机的 enabled 必须是布尔值

journal.cli.backup.config.invalid.offload.shape = 备份移出本机必须包含 { $enabled }、{ $budget_bytes }、{ $floor_bytes }

journal.cli.backup.config.invalid.offload.status = 备份移出本机状态必须是 { $ok_value }、{ $skipped_value }、{ $stalled_value } 或 { $error_value }

journal.cli.backup.config.invalid.restore.counters = 备份恢复计数器必须是非负整数

journal.cli.backup.config.invalid.restore.scope = 备份恢复范围必须是 { $day_value }、{ $all_value } 或 { $journal_value }

journal.cli.backup.config.invalid.restore.status = 备份恢复状态必须是 { $ok_value }、{ $no_op_value }、{ $refused_value }、{ $degraded_value } 或 { $error_value }

journal.cli.backup.config.invalid.retention.shape = 备份保留必须包含 { $hourly }、{ $daily }、{ $weekly }、{ $monthly }

journal.cli.backup.config.invalid.retention.value = 备份保留值必须是非负整数

journal.cli.backup.config.invalid.verification.status = 备份验证状态必须是 { $ok_value }、{ $skipped_value } 或 { $error_value }

journal.cli.backup.config.lock.timeout = 无法在 { $seconds } 秒内获取 { $path } 的锁

journal.cli.backup.config.missing.credential = 缺少备份凭据：{ $key }

journal.cli.backup.config.recovery.parse = 清理后，恢复密钥必须恰好包含 64 个 { $Crockford } 字符

journal.cli.backup.config.stored.keys = 备份密钥如有设置，必须是字符串

journal.cli.backup.config.teardown.recovery.corrupt = “关闭并删除备份”的记录已损坏或无效。

journal.cli.backup.config.teardown.recovery.delete = 无法删除“关闭并删除备份”的记录。

journal.cli.backup.config.teardown.recovery.read = 无法读取“关闭并删除备份”的记录。

journal.cli.backup.config.teardown.recovery.write = 无法保存“关闭并删除备份”的记录。

journal.cli.backup.config.unsupported.backend = 不支持此备份存储类型

journal.cli.backup.destination.backend.prefix = 备份库必须以 { $backend }: 开头（例如 { $example }）。

journal.cli.backup.destination.hosted = { $company } 运营你的备份存储空间，所以这里没有可更改的目的地。在服务门户中管理它。

journal.cli.backup.destination.refused.auth.failed = 目的地拒绝了凭据。没有保存任何内容。

journal.cli.backup.destination.refused.bucket.not.found = 这些凭据无法按该名称打开存储桶。检查备份库中的存储桶名称。没有保存任何内容。

journal.cli.backup.destination.refused.locked = 那里的备份正忙。稍后重试。没有保存任何内容。

journal.cli.backup.destination.refused.other = 无法打开目的地。检查备份库和凭据，然后重试。没有保存任何内容。

journal.cli.backup.destination.refused.repo.missing = 用这些凭据在那里未找到备份。没有保存任何内容。

journal.cli.backup.destination.refused.repository.key.refused = 那里已经有备份，你的恢复密钥无法打开它。选择另一个目的地。没有保存任何内容。

journal.cli.backup.destination.refused.timeout = 目的地没有及时响应。检查备份库和凭据，然后重试。没有保存任何内容。

journal.cli.backup.destination.setup.failed = 无法在那里设置备份（{ $reason }）。没有保存任何内容。

journal.cli.backup.destination.switch.confirm = 要切换，带上 { $confirm_new_repository_flag } 再运行一次。

journal.cli.backup.destination.switch.lead = 那是另一个备份库。你现有的备份留在原处，不会被改动，你的 journal 不会向这个新备份库备份，也不会从中恢复。

journal.cli.backup.enable.complete = 备份已启用。

journal.cli.backup.enable.complete.key = 备份已启用。你的恢复密钥：{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = 你的恢复密钥（写下来，这是恢复的唯一方法）：{ $line_break }{ $key_grid }{ $line_break }通过管道把密钥传回以确认：{ $command_enable }

journal.cli.backup.enable.destination.required = 先设置目的地：{ $command_destination_set }

journal.cli.backup.enable.key.mismatch = 恢复密钥不匹配。

journal.cli.backup.enable.repository.missing = 未找到备份库；预先初始化它，或在配置中设置 { $recovery_setting }。

journal.cli.backup.error = 错误：{ $message }

journal.cli.backup.help.destination = usage: { $syntax }

journal.cli.backup.help.offload = usage: { $syntax }

journal.cli.backup.help.recovery.key = usage: { $syntax }

journal.cli.backup.help.root = usage: { $syntax }

journal.cli.backup.hosted.field = 缺少 { $name }。

journal.cli.backup.init.code = 备份库初始化失败（{ $code_field }{ $returncode }）。

journal.cli.backup.init.failed = 备份库初始化失败。

journal.cli.backup.init.retained = 备份库初始化失败；所保留的操作状态需要检查。

journal.cli.backup.input.io = { $stdin_stream } I/O 错误。

journal.cli.backup.input.json = { $json_format } 在 { $stdin_stream } 上无效：{ $error }

journal.cli.backup.input.limit = { $stdin_stream } 请求超出 { $json_format } 的输入上限。

journal.cli.backup.input.object = { $stdin_stream } 应提供 { $json_format } 对象。

journal.cli.backup.offload.media.byte.overflow = 媒体字节合计超出上限

journal.cli.backup.offload.media.file.overflow = 媒体文件合计超出上限

journal.cli.backup.offload.preview.held = 只读的移出本机预览不可用。没有开始移出本机操作。

journal.cli.backup.offload.restore.day.invalid = 日期无效。

journal.cli.backup.offload.restore.day.or.all = 使用一个日期或 { $all_flag }，不能同时使用。

journal.cli.backup.offload.restore.day.required = 提供一个日期或 { $all_flag }。

journal.cli.backup.offload.restore.heading = 备份移出本机恢复：

journal.cli.backup.offload.restore.reason.archive.unbound = 你的 journal 无法确认有些文件在哪个备份中，因此没有恢复这些文件

journal.cli.backup.offload.restore.reason.backup.not.ready = 你的备份尚未设置，所以无法取回已移出本机的文件

journal.cli.backup.offload.restore.reason.destination.admission.failed = 你的 journal 无法打开你的备份

journal.cli.backup.offload.restore.reason.failed = 恢复在完成前停止了

journal.cli.backup.offload.restore.reason.insufficient.free.space = 这台电脑没有足够的可用空间来取回这些文件

journal.cli.backup.offload.restore.reason.ledger.degraded = 备份内容的记录有一部分无法读取，因此你的 journal 无法判断要恢复什么

journal.cli.backup.offload.restore.reason.legacy.read.failed = 你的 journal 的较早版本移出本机的媒体，其备份副本无法读取，所以没有恢复

journal.cli.backup.offload.restore.reason.legacy.review.held = 你的 journal 的较早版本移出本机的媒体无法与你的备份核对，所以没有恢复

journal.cli.backup.offload.restore.reason.legacy.verification.failed = 你的 journal 的较早版本移出本机的媒体，其备份副本与其记录不符，所以没有恢复

journal.cli.backup.offload.restore.reason.locked = 你的 journal 或备份正忙，因此恢复已停止。过几分钟重试；如果再次发生，获取帮助

journal.cli.backup.offload.restore.reason.missing.file.after.restore = 缺少一个本应恢复的文件

journal.cli.backup.offload.restore.reason.nothing.to.restore = 没有需要恢复的已移出本机内容

journal.cli.backup.offload.restore.reason.rclone.unavailable = { $rclone_program } 程序不可用

journal.cli.backup.offload.restore.reason.repo.missing = 你的 journal 在目的地找不到你的备份

journal.cli.backup.offload.restore.reason.restic.unavailable = { $restic_program } 备份程序不可用

journal.cli.backup.offload.restore.reason.restore.conflict = 这些文件里至少有一个，其应在的位置上已经有另一个文件，所以保留了已在那里的文件，没有恢复备份副本

journal.cli.backup.offload.restore.reason.restore.held = 你的 journal 无法继续进行恢复

journal.cli.backup.offload.restore.reason.restore.not.published = 这次至少有一个文件无法放回你的 journal，而且其位置上没有放入任何内容，所以稍后重试

journal.cli.backup.offload.restore.reason.segment.identity = 你的 journal 无法将有些文件匹配到它的任何录制文件，因此没有恢复这些文件

journal.cli.backup.offload.restore.reason.segment.missing = 有些文件所属的录制文件已不在你的 journal 中，因此没有恢复这些文件

journal.cli.backup.offload.restore.reason.stream.marker.failed = 文件已经恢复，但之后更新 journal 的记录失败

journal.cli.backup.offload.restore.reason.timeout = 你的备份响应时间过长，因此恢复已停止

journal.cli.backup.offload.restore.reason.unknown.code = 无原因停止（{ $code }）

journal.cli.backup.offload.restore.reason.verification.failed = 有一个已恢复的文件与应有的内容不符，所以它可能已损坏

journal.cli.backup.offload.restore.unfinished = 恢复没有顺利完成，所以稍后重试。

journal.cli.backup.offload.status.heading = 备份移出本机：

journal.cli.backup.offload.status.invalid = 移出本机状态无效。

journal.cli.backup.offload.status.overflow = 媒体状态合计超出上限

journal.cli.backup.offload.use.installed = 运行 `{ $command_offload_run }`，使用已安装的 { $program } 命令。

journal.cli.backup.output.json = 无法生成 { $json_format } 输出。

journal.cli.backup.pause.already = 备份已经暂停。

journal.cli.backup.pause.complete = 备份已暂停。运行 `{ $command_resume }` 继续备份。

journal.cli.backup.pause.off = 备份已关闭，所以没有可暂停的内容。

journal.cli.backup.payload.backend = 缺少存储类型。

journal.cli.backup.payload.credential = 缺少凭据：{ $key }。

journal.cli.backup.payload.credentials = 缺少凭据。

journal.cli.backup.payload.recovery.key = 缺少 { $key_field }。

journal.cli.backup.payload.repository = 缺少备份库。

journal.cli.backup.payload.unsupported = 不支持此存储类型。

journal.cli.backup.prune.complete = 按保留规则清理已完成。

journal.cli.backup.prune.detail.failure.rclone.unavailable = 清理失败：{ $rclone_program } 程序不可用。{ $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = 清理失败：{ $restic_program } 备份程序不可用。{ $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = 清理失败：目的地拒绝了此次写入

journal.cli.backup.prune.failure.auth.failed = 清理失败：备份密钥无法打开目的地。

journal.cli.backup.prune.failure.binding.invalid = 清理失败：你的 journal 与加密备份的关联被拒绝。

journal.cli.backup.prune.failure.binding.superseded = 清理失败：你的 journal 的另一个副本接管了加密备份。

journal.cli.backup.prune.failure.broker.error = 清理失败：{ $company } 运营的备份服务无法完成该请求

journal.cli.backup.prune.failure.broker.unreachable = 清理失败：无法连上 { $company } 运营的备份服务

journal.cli.backup.prune.failure.bucket.not.found = 清理失败：你的凭据无法打开备份库所指定的存储桶

journal.cli.backup.prune.failure.failed = 清理失败：它因错误停止了。

journal.cli.backup.prune.failure.journal.path.unresolved = 清理失败：无法找到你的 journal

journal.cli.backup.prune.failure.locked = 清理失败：目的地的备份已锁定，通常是因为有一次运行仍在进行，或有一次运行已中断

journal.cli.backup.prune.failure.rclone.unavailable = 清理失败：{ $rclone_program } 程序不可用

journal.cli.backup.prune.failure.repo.exists = 清理失败：那里已经有备份

journal.cli.backup.prune.failure.repo.missing = 清理失败：找不到你的备份目的地。

journal.cli.backup.prune.failure.repository.unsupported = 清理失败：你的备份设置中的备份库不以 { $s3_backend } 或 { $b2_backend } 开头，无法匹配其存储类型

journal.cli.backup.prune.failure.restic.unavailable = 清理失败：{ $restic_program } 备份程序不可用

journal.cli.backup.prune.failure.timeout = 清理失败：运行时间过长，已经停止

journal.cli.backup.prune.failure.unknown.code = 清理失败：无原因停止（{ $code }）

journal.cli.backup.prune.failure.unreachable = 清理失败：无法连上目的地

journal.cli.backup.prune.skipped = 已跳过清理（未启用或未配置）。

journal.cli.backup.recovery.key.missing = 未设置恢复密钥。

journal.cli.backup.restore.already.set.up = 无法开始恢复：你的 journal 已完成首次设置，所以无法用备份覆盖它。要使用备份，新建一个 journal，并在首次设置时选择恢复。

journal.cli.backup.restore.complete = 恢复已完成：{ $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }。

journal.cli.backup.restore.degraded.integrity.failed = 恢复已结束，但有问题：{ $counters }；备份未通过完整性检查，可能已损坏，因此未将你的 journal 设置为使用该备份（{ $reason_field }{ $code }）。

journal.cli.backup.restore.degraded.integrity.unverified = 恢复结束，但有问题：{ $counters }；随后的检查无法确认备份是否完好，因此未将你的 journal 设置为使用该备份（{ $reason_field }{ $code }）。

journal.cli.backup.restore.degraded.other = 恢复已结束，但有问题：{ $counters }；恢复已完成，但验证证据不足（{ $reason_field }{ $code }）。

journal.cli.backup.restore.degraded.restore.summary.missing = 恢复已结束，但有问题：{ $counters }；恢复摘要缺失或格式错误（{ $reason_field }{ $code }）。

journal.cli.backup.restore.failed.counters = 恢复失败：{ $counters }。

journal.cli.backup.restore.failure.body.rebuild.failed = 恢复失败：无法根据已恢复的文件重新构建你的 journal；{ $counters }。

journal.cli.backup.restore.failure.destination.admission.failed = 恢复失败：无法连上备份目的地；{ $counters }。

journal.cli.backup.restore.failure.destination.invalid = 恢复失败：备份目的地无效；{ $counters }。

journal.cli.backup.restore.failure.destination.publish.failed = 恢复失败：无法把已恢复的 journal 保存到其目的地；{ $counters }。

journal.cli.backup.restore.failure.full.scan.failed = 恢复失败：已恢复的 journal 的全量扫描失败；{ $counters }。

journal.cli.backup.restore.failure.insufficient.free.space = 恢复失败：这次恢复的可用空间不足，所以没有任何更改；{ $counters }。

journal.cli.backup.restore.failure.integrity.check.io.failed = 恢复失败：无法检查已恢复的文件；{ $counters }。

journal.cli.backup.restore.failure.integrity.failed = 恢复失败：备份未通过完整性检查，可能已损坏，因此未将你的 journal 设置为使用该备份；{ $counters }。

journal.cli.backup.restore.failure.integrity.unverified = 恢复失败：随后的检查无法确认备份是否完好，因此你的 journal 尚未准备就绪；{ $counters }。重新运行同一恢复命令，或新建一个 journal。

journal.cli.backup.restore.failure.invalid.key = 恢复失败：输入的恢复密钥与这份备份不匹配；{ $counters }。

journal.cli.backup.restore.failure.journal.already.set.up = 恢复失败：你的 journal 已完成首次设置，所以无法用备份覆盖它。要使用备份，新建一个 journal，并在首次设置时选择恢复；{ $counters }。

journal.cli.backup.restore.failure.journal.snapshot.not.found = 恢复失败：未找到你的 journal 的备份；{ $counters }。

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = 恢复失败：无法保存恢复确认；{ $counters }。

journal.cli.backup.restore.failure.recovery.key.publish.failed = 恢复失败：无法保存恢复密钥；{ $counters }。

journal.cli.backup.restore.failure.restic.unavailable = 恢复失败：{ $restic_program } 备份程序不可用；{ $counters }。

journal.cli.backup.restore.failure.restore.failed = 恢复失败：恢复没有完成；{ $counters }。

journal.cli.backup.restore.failure.restore.io.failed = 恢复失败：恢复期间无法写入文件；{ $counters }。

journal.cli.backup.restore.failure.restore.record.failed = 恢复失败：无法保存这次恢复的结果记录；{ $counters }。

journal.cli.backup.restore.failure.restore.summary.missing = 恢复失败：恢复已经结束，但其摘要缺失；{ $counters }。

journal.cli.backup.restore.failure.snapshot.catalog.invalid = 恢复失败：备份列表无效；{ $counters }。

journal.cli.backup.restore.failure.snapshot.list.failed = 恢复失败：无法获取备份列表；{ $counters }。

journal.cli.backup.restore.failure.snapshot.list.io.failed = 恢复失败：无法读取备份列表；{ $counters }。

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = 恢复失败：匹配到不止一份备份，且无法自动选定；{ $counters }。

journal.cli.backup.restore.failure.unknown.code = 恢复失败：无原因停止（{ $code }）；{ $counters }。

journal.cli.backup.restore.hosted.choose.ambiguous = 快照“{ $snapshot }”匹配到不止一份备份，无法选定用于恢复。

journal.cli.backup.restore.hosted.choose.cancelled = 在选择备份前已取消恢复。

journal.cli.backup.restore.hosted.choose.empty = 未找到可用于这次恢复的备份。

journal.cli.backup.restore.hosted.choose.heading = 可用备份：

journal.cli.backup.restore.hosted.choose.invalid = 输入列表中的序号、快照 ID，或输入 { $quit } 以取消。

journal.cli.backup.restore.hosted.choose.missing = 未找到与快照“{ $snapshot }”匹配的备份。

journal.cli.backup.restore.hosted.choose.noninteractive = 有多个备份可用。用 { $flag } 重新运行以选择一个。

journal.cli.backup.restore.hosted.choose.prompt = 输入备份序号或快照 ID（或输入 { $quit } 以取消）：

journal.cli.backup.restore.hosted.done = 恢复完成。

journal.cli.backup.restore.hosted.done.snapshot = 已恢复备份 { $snapshot }。

journal.cli.backup.restore.hosted.error.capability = 你的 journal 无法启动恢复会话。

journal.cli.backup.restore.hosted.error.degraded = 恢复已完成，但存在问题，需要处理。

journal.cli.backup.restore.hosted.error.failed = 恢复失败。

journal.cli.backup.restore.hosted.error.operation.missing = 恢复在完成前停止了状态上报。

journal.cli.backup.restore.hosted.error.portal.url = 你的 journal 返回的批准 URL 缺失或不安全。

journal.cli.backup.restore.hosted.error.recovery.mismatch = 请求的快照或子树与待处理的恢复不匹配（{ $snapshot }，{ $subtree }）。

journal.cli.backup.restore.hosted.error.recovery.not.hosted = 你的 journal 正暂停在从你自己的存储空间恢复的状态，而不是由 { $company } 运营的加密备份。改为运行 { $cmd }。

journal.cli.backup.restore.hosted.error.recovery.state = 你的 journal 正暂停在恢复状态（{ $state }），目前无法开始恢复由 { $company } 运营的加密备份。运行 { $cmd } 以查看它。

journal.cli.backup.restore.hosted.error.refused = 恢复被拒绝。

journal.cli.backup.restore.hosted.error.subscription = 加密备份尚未开启。在服务门户里完成开启，然后再试一次恢复。

journal.cli.backup.restore.hosted.error.timeout = 等待恢复批准超时。

journal.cli.backup.restore.hosted.help = usage: { $cmd }{ $line_break }{ $line_break }在运行中的 journal 本机连接上，在首次设置期间或在暂停恢复该备份时，恢复由 { $company } 运营的加密备份。{ $line_break }{ $line_break }选项：{ $line_break }  { $flag_file }  从文件读取恢复密钥{ $line_break }  { $flag_stdin }        从标准输入读取恢复密钥{ $line_break }  { $flag_snap }           要恢复（或在恢复中核对）的快照 ID{ $line_break }  { $flag_sub }       核对预期的子树{ $line_break }  { $flag_wait }       等待服务门户批准的秒数（默认 900）{ $line_break }  { $flag_poll }      两次状态检查之间的秒数（默认 2）{ $line_break }  { $flag_no_qr }                     跳过打印终端二维码{ $line_break }  { $flag_ascii }                  用纯 ASCII 绘制终端二维码{ $line_break }  { $flag_json }                      打印一条 JSON 结果（批准链接输出到 stderr）

journal.cli.backup.restore.hosted.portal = 在服务门户中批准这次恢复（任意浏览器）：{ $url }

journal.cli.backup.restore.hosted.prompt.key = 恢复密钥：

journal.cli.backup.restore.hosted.usage.missing.value = 缺少 { $flag } 的值。

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } 必须是正整数秒数。

journal.cli.backup.restore.hosted.usage.unknown = 无法识别用于 { $cmd } 的选项或参数：{ $arg }

journal.cli.backup.restore.hosted.waiting = 正在等待服务门户中的批准…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = 写入结果记录也失败：无法根据已恢复的文件重新构建你的 journal。

journal.cli.backup.restore.recording.failure.destination.admission.failed = 写入结果记录也失败：无法连上备份目的地。

journal.cli.backup.restore.recording.failure.destination.invalid = 写入结果记录也失败：备份目的地无效。

journal.cli.backup.restore.recording.failure.destination.publish.failed = 写入结果记录也失败：无法把已恢复的 journal 保存到其目的地。

journal.cli.backup.restore.recording.failure.full.scan.failed = 写入结果记录也失败：已恢复的 journal 的全量扫描失败。

journal.cli.backup.restore.recording.failure.insufficient.free.space = 写入结果记录也失败：这次恢复的可用空间不足，所以没有任何更改。

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = 写入结果记录也失败：无法检查已恢复的文件。

journal.cli.backup.restore.recording.failure.integrity.failed = 写入结果记录也失败：备份未通过完整性检查，可能已损坏，因此未将你的 journal 设置为使用该备份。

journal.cli.backup.restore.recording.failure.integrity.unverified = 记录结果也失败了：随后的检查无法确认备份是否完好，因此你的 journal 尚未准备就绪。

journal.cli.backup.restore.recording.failure.invalid.key = 写入结果记录也失败：输入的恢复密钥与这份备份不匹配。

journal.cli.backup.restore.recording.failure.journal.already.set.up = 写入结果记录也失败：你的 journal 已完成首次设置，所以无法用备份覆盖它。要使用备份，新建一个 journal，并在首次设置时选择恢复。

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = 写入结果记录也失败：未找到你的 journal 的备份。

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = 写入结果记录也失败：无法保存恢复确认。

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = 写入结果记录也失败：无法保存恢复密钥。

journal.cli.backup.restore.recording.failure.restic.unavailable = 写入结果记录也失败：{ $restic_program } 备份程序不可用。

journal.cli.backup.restore.recording.failure.restore.failed = 写入结果记录也失败：恢复没有完成。

journal.cli.backup.restore.recording.failure.restore.io.failed = 写入结果记录也失败：恢复期间无法写入文件。

journal.cli.backup.restore.recording.failure.restore.record.failed = 写入结果记录也失败：无法保存这次恢复的结果记录。

journal.cli.backup.restore.recording.failure.restore.summary.missing = 写入结果记录也失败：恢复已经结束，但其摘要缺失。

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = 写入结果记录也失败：备份列表无效。

journal.cli.backup.restore.recording.failure.snapshot.list.failed = 写入结果记录也失败：无法获取备份列表。

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = 写入结果记录也失败：无法读取备份列表。

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = 写入结果记录也失败：匹配到不止一份备份，且无法自动选定。

journal.cli.backup.restore.recording.failure.unknown.code = 写入结果记录也失败：无原因停止（{ $code }）。

journal.cli.backup.restore.unrecorded = 恢复已完成，但写入结果记录失败：{ $counters }（{ $reason_field }{ $restore_record }）。

journal.cli.backup.resume.complete = 备份已继续。下次备份会照常按计划运行。

journal.cli.backup.resume.not.paused = 备份未暂停。

journal.cli.backup.rotation.failed = 轮换失败：失败。

journal.cli.backup.rotation.failure.access = 轮换失败：目的地拒绝了此次写入

journal.cli.backup.rotation.failure.auth.failed = 轮换失败：备份密钥无法打开目的地。

journal.cli.backup.rotation.failure.binding.invalid = 轮换失败：你的 journal 与加密备份的关联被拒绝。

journal.cli.backup.rotation.failure.binding.superseded = 轮换失败：你的 journal 的另一个副本接管了加密备份。

journal.cli.backup.rotation.failure.broker.error = 轮换失败：{ $company } 运营的备份服务无法完成该请求

journal.cli.backup.rotation.failure.broker.unreachable = 轮换失败：无法连上 { $company } 运营的备份服务

journal.cli.backup.rotation.failure.bucket.not.found = 轮换失败：你的凭据无法打开备份库所指定的存储桶

journal.cli.backup.rotation.failure.failed = 轮换失败：它因错误停止了。

journal.cli.backup.rotation.failure.journal.path.unresolved = 轮换失败：无法找到你的 journal

journal.cli.backup.rotation.failure.locked = 轮换失败：目的地的备份已锁定，通常是因为有一次运行仍在进行，或有一次运行已中断

journal.cli.backup.rotation.failure.rclone.unavailable = 轮换失败：{ $rclone_program } 程序不可用

journal.cli.backup.rotation.failure.repo.exists = 轮换失败：那里已经有备份

journal.cli.backup.rotation.failure.repo.missing = 轮换失败：找不到你的备份目的地。

journal.cli.backup.rotation.failure.repository.unsupported = 轮换失败：你的备份设置中的备份库不以 { $s3_backend } 或 { $b2_backend } 开头，无法匹配其存储类型

journal.cli.backup.rotation.failure.restic.unavailable = 轮换失败：{ $restic_program } 备份程序不可用

journal.cli.backup.rotation.failure.timeout = 轮换失败：运行时间过长，已经停止

journal.cli.backup.rotation.failure.unknown.code = 轮换失败：无原因停止（{ $code }）

journal.cli.backup.rotation.failure.unreachable = 轮换失败：无法连上目的地

journal.cli.backup.rotation.key = 新的恢复密钥（写下来）：{ $line_break }{ $key_grid }

journal.cli.backup.rotation.skipped = 已跳过恢复密钥轮换（备份未配置）。

journal.cli.backup.run.complete = 备份已完成（数据快照 { $snapshot }）。

journal.cli.backup.run.failure.access = 备份失败：目的地拒绝了此次写入

journal.cli.backup.run.failure.auth.failed = 备份失败：备份密钥无法打开目的地。

journal.cli.backup.run.failure.binding.invalid = 备份失败：你的 journal 与加密备份的关联被拒绝。

journal.cli.backup.run.failure.binding.superseded = 备份失败：你的 journal 的另一个副本接管了加密备份。

journal.cli.backup.run.failure.broker.error = 备份失败：{ $company } 运营的备份服务无法完成该请求

journal.cli.backup.run.failure.broker.unreachable = 备份失败：无法连上 { $company } 运营的备份服务

journal.cli.backup.run.failure.bucket.not.found = 备份失败：你的凭据无法打开备份库所指定的存储桶

journal.cli.backup.run.failure.failed = 备份失败：它因错误停止了。


journal.cli.backup.run.failure.journal.path.unresolved = 备份失败：无法找到你的 journal

journal.cli.backup.run.failure.locked = 备份失败：目的地的备份已锁定，通常是因为有一次运行仍在进行，或有一次运行已中断

journal.cli.backup.run.failure.rclone.unavailable = 备份失败：{ $rclone_program } 程序不可用

journal.cli.backup.run.failure.repo.exists = 备份失败：那里已经有备份

journal.cli.backup.run.failure.repo.missing = 备份失败：找不到你的备份目的地。

journal.cli.backup.run.failure.repository.unsupported = 备份失败：你的备份设置中的备份库不以 { $s3_backend } 或 { $b2_backend } 开头，无法匹配其存储类型

journal.cli.backup.run.failure.restic.unavailable = 备份失败：{ $restic_program } 备份程序不可用

journal.cli.backup.run.failure.timeout = 备份失败：运行时间过长，已经停止

journal.cli.backup.run.failure.unknown.code = 备份失败：无原因停止（{ $code }）

journal.cli.backup.run.failure.unreachable = 备份失败：无法连上目的地

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
    *[other] 备份不完整（数据快照 { $snapshot }）。有 { $count } 个文件无法读取，所以没有写入。修复后再次运行 `{ $command }`。
    }

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
    *[other] 备份不完整（数据快照 { $snapshot }）。有 { $count } 个文件无法读取，所以没有写入。第一个读取错误：{ $reason }。修复后再次运行 `{ $command }`。
    }

journal.cli.backup.run.partial.snapshot.unmeasured = 备份不完整（数据快照 { $snapshot }）。有些文件无法读取，所以没有写入。修复后再次运行 `{ $command_run }`。

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
    *[other] 备份不完整。有 { $count } 个文件无法读取，所以没有写入，而且无法确认数据快照。修复后再次运行 `{ $command }`。
    }

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
    *[other] 备份不完整。有 { $count } 个文件无法读取，所以没有写入，而且无法确认数据快照。第一个读取错误：{ $reason }。修复后再次运行 `{ $command }`。
    }

journal.cli.backup.run.partial.unconfirmed.unmeasured = 备份不完整。有些文件无法读取，所以没有写入，而且无法确认数据快照。修复后再次运行 `{ $command_run }`。

journal.cli.backup.run.skipped = 已跳过备份（未启用或未配置）。

journal.cli.backup.teardown.backup.only.held = 你的备份留着你的部分媒体的唯一副本，所以没有对备份做任何更改。先从备份页恢复全部内容，然后重试。

journal.cli.backup.teardown.confirm = 拒绝在没有 { $yes_flag } 的情况下删除备份。这会删除所有数据快照。

journal.cli.backup.teardown.prelaunch.held = 关闭并删除你的备份在这里不可用。没有对备份做任何更改。

journal.cli.backup.usage.destination = { $command }: error: 无法识别的参数：{ $arguments }

journal.cli.backup.usage.missing.destination = { $command }: error: 以下参数是必需的：{ $required }

journal.cli.backup.usage.missing.offload = { $command }: error: 以下参数是必需的：{ $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: error: 以下参数是必需的：{ $required }

journal.cli.backup.usage.missing.root = { $command }: error: 以下参数是必需的：{ $required }

journal.cli.backup.usage.offload = { $command }: error: 无法识别的参数：{ $arguments }

journal.cli.backup.usage.recovery.key = { $command }: error: 无法识别的参数：{ $arguments }

journal.cli.backup.usage.root = { $command }: error: 无法识别的参数：{ $arguments }

journal.cli.client.date.short = { $month }{ $day }日 { $weekday }

journal.cli.client.date.short.year = { $year }年{ $month }{ $day }日 { $weekday }

journal.cli.client.erase.backups.conflict = 错误：选择 { $from_backups } 或 { $skip_backups }，两者不可同时使用。

journal.cli.client.erase.backups.missing = 错误：还没有设置备份，所以没有可以从中移除它的备份。

journal.cli.client.erase.backups.next = 接下来会从你的备份中移除它。

journal.cli.client.erase.backups.resume = 继续备份后，会从你的备份中移除它。

journal.cli.client.erase.backups.unchecked = 错误：你的 journal 刚刚无法检查你的备份。重试，或传入 { $skip_backups } 来抹掉，同时不从你的备份中移除它。

journal.cli.client.error.detail = 错误：{ $detail }

journal.cli.client.error.malformed = 无法读取 journal 的响应。

journal.cli.client.error.not.set.up = 你的 journal 还没有设置。完成首次设置，然后重试。

journal.cli.client.error.target.unavailable = 无法连接到选定的 journal。检查它是否正在运行，以及套接字或端口是否属于它。要选择 TCP 端口，设置 { $variable }。

journal.cli.client.error.target.unavailable.v2 = 无法连接到选定的 journal。确保你的 journal 正在运行（运行 { $up_cmd }、打开 journal 应用或用 { $doctor_cmd } 检查），或设置 { $variable } 来选择 TCP 端口。要连接编程智能体，运行 { $mcp_cmd }。

journal.cli.client.error.timeout = journal 没有及时响应。

journal.cli.client.error.unreachable = 无法通过 { $http } 连上你的 journal。

journal.cli.client.error.unreachable.v2 = 无法通过 { $http } 连上你的 journal。确保你的 journal 正在运行（运行 { $up_cmd }、打开 journal 应用或用 { $doctor_cmd } 检查）。要连接编程智能体，运行 { $mcp_cmd }。

journal.cli.client.error.unreadable = journal 返回了无法读取的错误。

journal.cli.client.lock.acquire = 获取配套文件锁失败：{ $error }

journal.cli.client.lock.open = 无法打开锁文件：{ $error }

journal.cli.client.missing.argument = 错误：缺少参数 { $argument }

journal.cli.client.network.cli.pair.join.hint = 用以下方式关联这台设备：

journal.cli.client.network.cli.pair.local.network.closed = 无法开始配对。你的 journal 不对你网络上的设备开放。运行 `{ $call_open }`，以便通过你的网络配对另一台设备，或打开专用网络，通过中继配对。

journal.cli.client.network.cli.pair.no.lan.address = 无法开始配对。你的 journal 还没有可连上的网络地址。打开专用网络，以便从任何地方配对，或把这台设备连到你的家庭网络。

journal.cli.client.network.clients.empty = 没有已授权的客户端。

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  上次出现 { $when }

journal.cli.client.network.device.fingerprint.absent = 没有密钥指纹为 { $fingerprint } 的已配对设备

journal.cli.client.network.device.label.absent = 没有标签为 { $label } 的已配对设备

journal.cli.client.network.device.label.cleared = 设备标签已设置为：（已清除）

journal.cli.client.network.device.label.set = 设备标签已设置为：{ $label }

journal.cli.client.network.devices.empty = 还没有关联的设备。

journal.cli.client.network.devices.seen = - { $label } · 添加于 { $added } · 上次出现 { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = 已配对设备：{ $total }

journal.cli.client.network.journal.id = journal id:     { $id }

journal.cli.client.network.label.options = 错误：只能指定 { $label } 或 { $clear } 其中一个。

journal.cli.client.network.linked.systems.heading = 已关联的系统：

journal.cli.client.network.listen.state = { $protocol } 状态：（查询 { $convey } { $path } 获取实时状态）

journal.cli.client.network.local.network.open = 你的 journal 对你网络上的设备开放。同一网络上的设备可以直接和它配对。

journal.cli.client.network.local.network.this.pc = 你的 journal 不对你网络上的设备开放。这台电脑上的 { $brand } 应用仍然可以配对；专用网络打开后，通过中继的设备也可以配对。

journal.cli.client.network.local.network.windows.asks = windows 可能会询问 journal 能否使用你的网络。标准账户下，必须由管理员允许。如果 windows 没有询问，而设备仍然连不上你的 journal，windows 里先前的选择可能正在阻止 journal。管理员可以打开 { $security }，在 { $firewall } 中允许 journal 使用网络。

journal.cli.client.network.mark.none = 你的 journal 的身份会在首次设置中锁定其标记时创建。

journal.cli.client.network.mark.unavailable = 你的 journal 标记：目前不可用

journal.cli.client.network.observer.pause = { $verb } 还不可用。

journal.cli.client.network.operation = 操作：{ $phase }

journal.cli.client.network.option.float = 错误：选项需要一个浮点数。

journal.cli.client.network.pair.complete = 配对请求已完成；设备应出现在 `{ $command }` 中。

journal.cli.client.network.pair.device = 设备：{ $device }

journal.cli.client.network.pair.expired = 已超时。配对码已过期。

journal.cli.client.network.pair.fingerprint = { $ca } 密钥指纹：{ $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = 标记：{ $mark }

journal.cli.client.network.pair.paired = 已配对：{ $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }fingerprint: { $fingerprint }

journal.cli.client.network.pair.wait = 正在等待已关联的系统…

journal.cli.client.network.portal.approve = 继续并批准 → { $url }

journal.cli.client.network.posture.direct = 接入方式：直连

journal.cli.client.network.posture.private = 接入方式：专用网络

journal.cli.client.network.private.enrolled = 已登记：是

journal.cli.client.network.private.link.needs.subscription = 你的专用网络还没有打开。你的同意已保存。到服务门户完成开通，然后在这里再打开一次：

journal.cli.client.network.private.link.setting.up = 正在设置你的专用网络…

journal.cli.client.network.private.link.subscribing = 你的专用网络还没有打开。你的同意已保存。在一小时内到服务门户完成开通，你的 journal 会自动启用专用网络：

journal.cli.client.network.private.state.enabled = 状态：已启用

journal.cli.client.network.private.state.inconsistent = 状态：需要修复

journal.cli.client.network.private.state.not.enabled = 状态：未启用

journal.cli.client.network.private.state.other = 状态：{ $state }

journal.cli.client.network.private.state.unknown = 状态：未知

journal.cli.client.network.private.unenrolled = 已登记：否

journal.cli.client.network.reach.direct = 连接途径：直连

journal.cli.client.network.reach.private = 连接途径：专用网络

journal.cli.client.network.relay.url = 中继 URL：{ $url }

journal.cli.client.network.role.invalid = 无效角色；应为其中之一：{ $phone }, { $observer }

journal.cli.client.network.status.enrolled = 已登记：是

journal.cli.client.network.status.network.enabled = 专用网络：已启用

journal.cli.client.network.status.network.inconsistent = 专用网络：需要修复

journal.cli.client.network.status.network.not.enabled = 专用网络：未启用

journal.cli.client.network.status.network.other = 专用网络：{ $state }

journal.cli.client.network.status.network.unknown = 专用网络：未知

journal.cli.client.network.status.relay = 中继 URL：{ $url }

journal.cli.client.network.status.relay.absent = 中继 URL：无

journal.cli.client.network.status.unenrolled = 已登记：否

journal.cli.client.network.time.day = { $quantity ->
   *[other] { $quantity } 天前
    }

journal.cli.client.network.time.hour = { $quantity ->
   *[other] { $quantity } 小时前
    }

journal.cli.client.network.time.minute = { $quantity ->
   *[other] { $quantity } 分钟前
    }

journal.cli.client.network.time.month = { $quantity ->
   *[other] { $quantity } 个月前
    }

journal.cli.client.network.time.second = { $quantity ->
   *[other] { $quantity } 秒前
    }

journal.cli.client.network.time.week = { $quantity ->
   *[other] { $quantity } 周前
    }

journal.cli.client.network.timeout.integer = 错误：选项 { $flag } 需要一个整数。

journal.cli.client.network.unpaired = 已解除配对。

journal.cli.client.option.required = 错误：必须提供选项 { $option }。

journal.cli.client.option.unknown = 错误：未知选项 { $option }。

journal.cli.client.option.value = 错误：选项 { $option } 需要一个参数。

journal.cli.client.port.invalid = { $variable } 必须是 1 到 65535 之间的整数。

journal.cli.client.qr.too.large = 链接太长，无法显示为终端 { $qr } 码；复制上面的链接。

journal.cli.client.stdin.read = 原生 { $brand } { $input } 读取失败：{ $error }

journal.cli.client.transport.timeout = { $method } { $path } 超过本机 { $service } 的时限（connect={ $connect }s, read={ $read }s, total={ $total }s）

journal.cli.client.transport.timeout.open = { $method } { $path } 超过本机 { $service } 的时限（connect={ $connect }s, read=none, total=none）

journal.cli.client.trash.moved = 已把 '{ $name }' 移到回收站。

journal.cli.client.trash.moved.day = 已把 '{ $name }' 移到回收站。除非恢复，否则会在 { $day } 抹掉。

journal.cli.client.trash.moved.failed = 已把 '{ $name }' 移到回收站。现在无法抹掉。

journal.cli.client.trash.moved.failed.day = 已把 '{ $name }' 移到回收站。现在无法抹掉。除非恢复，否则会在 { $day } 抹掉。

journal.cli.importer.arg.archive.conflict.commands = 无法识别的参数：互相冲突的音频存档命令

journal.cli.importer.arg.archive.conflict.flags = 无法识别的参数：互相冲突的音频存档旗标

journal.cli.importer.arg.archive.identity.scope = --archive-identity 仅能与 --audio-archive 一起使用

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity 必须是 SHA-256 身份

journal.cli.importer.arg.error = solstone journal importer: error: { $detail }

journal.cli.importer.arg.expected.one = 参数 { $argument }：需要一个参数

journal.cli.importer.arg.facet.scope = --facet 仅在导入一个音频或文本文件，或一次身体数据导入时有效

journal.cli.importer.arg.invalid.int = 参数 { $flag }：无效的整数值：'{ $value }'

journal.cli.importer.arg.media.required = 需要以下参数：media

journal.cli.importer.arg.offset.limit.scope = 无法识别的参数：--offset/--limit 仅能与 --audio-archive-members 一起使用

journal.cli.importer.arg.resume.scope = 无法识别的参数：--resume 仅能与 --audio-archive 一起使用

journal.cli.importer.arg.source.zone.scope = 无法识别的参数：--source-zone 仅能与 --audio-archive 一起使用

journal.cli.importer.arg.unrecognized = 无法识别的参数：{ $arguments }

journal.cli.importer.arg.usage = usage: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = 音频存档 { $run_id }：{ $members }、{ $source_bytes }、{ $days }、{ $tiles }

journal.cli.importer.audio.archive.changed = 音频存档在预览后已改变；再次预览

journal.cli.importer.audio.archive.complete.line2 = 已在 { $tiles }中保存 { $parts }；{ $pending } 个待处理，{ $processed } 个已处理，{ $unavailable } 个不可用，{ $rejected } 个已拒绝

journal.cli.importer.audio.archive.dry.run.resume = 用 --audio-archive-status 查看一次已准入的运行

journal.cli.importer.audio.archive.failed = 音频存档失败：{ $error }

journal.cli.importer.audio.archive.folder.needs.zone = 文件夹需要 --source-zone

journal.cli.importer.audio.archive.left.out.header = 未纳入：

journal.cli.importer.audio.archive.left.out.inline = 未纳入：{ $counts }

journal.cli.importer.audio.archive.members.failed = 音频存档成员失败：{ $error }

journal.cli.importer.audio.archive.members.summary = 音频存档成员：run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = 音频存档预览：{ $members }、{ $source_bytes }、{ $days }、{ $tiles }

journal.cli.importer.audio.archive.progress.saved = 已保存 { $saved }，共 { $total }（{ $tiles }）

journal.cli.importer.audio.archive.span.line = 时段：{ $span }

journal.cli.importer.audio.archive.span.none = 无

journal.cli.importer.audio.archive.span.range = { $first } 至 { $last }

journal.cli.importer.audio.archive.status.failed = 音频存档状态失败：{ $error }

journal.cli.importer.audio.archive.status.summary = 音频存档状态：run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = 时区在预览后已改变；再次预览

journal.cli.importer.audio.complete = 通用音频导入完成：{ $outcome }

journal.cli.importer.audio.dropped.notice = 这段录音中 { $ranges } 处的内容未能导入。其余部分已在你的 journal 里，再次导入该文件会重复添加已导入的部分。

journal.cli.importer.audio.dropped.range = { $start } 到 { $end }

journal.cli.importer.audio.failed = 音频导入失败：{ $error }

journal.cli.importer.audio.manifest.failed = 音频已导入并保存到你的 journal，但无法把此文件标为已导入，所以再次导入会再添加一次：{ $error }

journal.cli.importer.audio.processing.failed = 音频导入处理失败：{ $segments }

journal.cli.importer.audio.processing.stalled = 导入器停止等待时，音频导入仍在处理：{ $segments }

journal.cli.importer.audio.runtime.failed = 音频导入运行时失败：{ $error }

journal.cli.importer.backends.header = 可同步的后端：

journal.cli.importer.blog.by = 作者：{ $value }

journal.cli.importer.blog.choose = 选择…

journal.cli.importer.blog.clock = 在时钟回拨时，这些条目应采用哪一次出现的时间？

journal.cli.importer.blog.comments = 包含评论及其作者

journal.cli.importer.blog.conflict = 也要把 { $value } 的这个版本添加到你的 journal 吗？

journal.cli.importer.blog.current.mood = 记录的心情：{ $value }

journal.cli.importer.blog.current.music = 音乐：{ $value }

journal.cli.importer.blog.description = 把旧博客里的文章和评论导入你的 journal

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = 第一次出现

journal.cli.importer.blog.future = 日期在未来的条目

journal.cli.importer.blog.kept = 你的 journal 保留了你的博客导出副本

journal.cli.importer.blog.later = 第二次出现

journal.cli.importer.blog.links = 作为链接保留的媒体引用：{ $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = 没有可用日期的条目

journal.cli.importer.blog.missingid = 没有 ID 的条目

journal.cli.importer.blog.name = 这个博客的名称（同一博客的其他导出使用相同名称）

journal.cli.importer.blog.no = 否

journal.cli.importer.blog.on = 回复文章 { $value }

journal.cli.importer.blog.originals = 保留所附媒体的副本

journal.cli.importer.blog.orphans = 此导出中没有对应文章的回复：{ $value }

journal.cli.importer.blog.other = 其他博客网站

journal.cli.importer.blog.partial = 不包含上面列出的项而继续？

journal.cli.importer.blog.platform = 这个博客来自哪里？

journal.cli.importer.blog.reply = 回复

journal.cli.importer.blog.revised = 此条目的另一个版本

journal.cli.importer.blog.revision = 添加这个版本

journal.cli.importer.blog.skip = 跳过这个版本

journal.cli.importer.blog.skipped = 已跳过的条目：{ $value }

journal.cli.importer.blog.undated = 回复日期未知，显示在文章所在日期

journal.cli.importer.blog.unplacedmedia = 没有对应文章的媒体

journal.cli.importer.blog.untitled = 无标题文章

journal.cli.importer.blog.yes = 是

journal.cli.importer.blog.zone = 这个博客使用的时区

journal.cli.importer.body.apple.already.ran = 这次导入已经运行过，所以没有迁入任何内容。从 Apple Health 卡片重新开始一次。

journal.cli.importer.body.apple.card.only = --import-id 只用于从它的卡片保存 Apple Health 导出，所以没有迁入任何内容。

journal.cli.importer.body.apple.preview.intro = 这像是一份 Apple Health 导出。保存它会读取 { $head }，以及 { $tail }。

journal.cli.importer.body.apple.preview.moves = { $quantity ->
   *[other] 如果回答“是”，可能会移动最多 { $count } 条已列在另一个分面下的记录。
    }

journal.cli.importer.body.apple.preview.span = 范围从 { $first } 到 { $last }：{ $workouts }，由睡眠阶段汇总的 { $nights }，{ $mindful }，{ $readings }，{ $daily }，以及 { $logged }。

journal.cli.importer.body.apple.reads.daily = 步数和距离这样的每日合计

journal.cli.importer.body.apple.reads.logged = 食物和症状这样的记录

journal.cli.importer.body.apple.reads.mindful = 正念时长

journal.cli.importer.body.apple.reads.readings = 心率和其他读数

journal.cli.importer.body.apple.reads.sleep = 睡眠

journal.cli.importer.body.apple.reads.workouts = 体能训练

journal.cli.importer.body.apple.unknown.import = --import-id 没有指向任何导入，所以没有迁入任何内容。

journal.cli.importer.body.apple.whole = Apple Health 导入总会读取整份导出，所以不接受 --date-from、--date-to 或 --force。没有保存任何内容；去掉它们再运行。

journal.cli.importer.body.apple.wrong.export = 那次导入没有留着这份导出，所以没有迁入任何内容。

journal.cli.importer.body.days.hidden = { $quantity ->
   *[other] 归档文件里有 { $count } 天的身体数据已隐藏，所以在这个 journal 里也已隐藏。
    }

journal.cli.importer.body.facet.ask.existing = 把体能训练、睡眠和其他身体数据归入你命名的分面 { $facet }？

journal.cli.importer.body.facet.ask.make.body = 为你的体能训练、睡眠和其他身体数据建立身体分面？

journal.cli.importer.body.facet.ask.unmute = 你的身体分面已静音。为你的体能训练、睡眠和其他身体数据取消静音？

journal.cli.importer.body.facet.moves.body = { $quantity ->
   *[other] 如果回答“是”，最多可能会从 { $from } 移动 { $count } 条已列在活动视图上的记录。
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
   *[other] 如果回答“是”，会从 { $from } 移动 { $count } 次已归档的体能训练。
    }

journal.cli.importer.body.facet.no.means.body = 如果你选否，新的体能训练和睡眠不会列在活动视图上，仅限某些分面的智能体也看不到它们。搜索和身体视图仍会显示它们。

journal.cli.importer.body.facet.no.means.strava = 如果你选否，新的体能训练不会列在活动视图上，也不会从中识别出人物或事物，仅限某些分面的智能体也看不到它们。搜索和身体视图仍会显示它们。

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = 无法保存你的回答：{ $error }

journal.cli.importer.body.oura.bad.date = { $flag } 接受 2026-01-31 这样的日期，而 { $text } 不是。没有读取任何内容。

journal.cli.importer.body.oura.date.to.needs.from = --date-to 需要配上 --date-from。没有读取任何内容。

journal.cli.importer.body.oura.range.future = 这个范围超过了今天，Oura 那里还没有内容。没有读取任何内容。

journal.cli.importer.body.oura.window.conflict = 用 --window-days 或日期，不要同时用。没有读取任何内容。

journal.cli.importer.body.oura.window.zero = --window-days 至少需要 1 天。没有读取任何内容。

journal.cli.importer.body.zones.hours = { $quantity ->
   *[other] { $count } 小时的 { $source } 可能会显示在错误的时间：它们的保存时区与这个 journal 为 { $source } 留着的时区不同。
    }

journal.cli.importer.body.zones.under.hour = 不到 1 小时的 { $source } 可能会显示在错误的时间：它的保存时区与这个 journal 为 { $source } 留着的时区不同。

journal.cli.importer.connect.available = 可连接的后端：oura, plaud

journal.cli.importer.connect.oura.both.required = Oura 同时需要客户端 ID 和客户端密钥，所以没有保存任何内容。

journal.cli.importer.connect.oura.done = Oura 已连接，连接保存在这个 journal 的设置里。

journal.cli.importer.connect.oura.scopes = 请求的权限：{ $scopes }

journal.cli.importer.connect.unknown.backend = 未知的连接后端：{ $backend }

journal.cli.importer.count.attendee = { $quantity ->
   *[other] { $count } 位不重复的参与者
    }

journal.cli.importer.count.calendar.event = { $quantity ->
   *[other] { $count } 个日程
    }

journal.cli.importer.count.conversation = { $quantity ->
   *[other] { $count } 个对话
    }

journal.cli.importer.count.daily.total = { $quantity ->
   *[other] { $count } 个每日合计
    }

journal.cli.importer.count.day = { $quantity ->
   *[other] { $count } 天
    }

journal.cli.importer.count.entity = { $quantity ->
   *[other] { $count } 个实体
    }

journal.cli.importer.count.event = { $quantity ->
   *[other] { $count } 个事件
    }

journal.cli.importer.count.facet = { $quantity ->
   *[other] { $count } 个分面
    }

journal.cli.importer.count.logged.entry = { $quantity ->
   *[other] { $count } 条记录
    }

journal.cli.importer.count.member = { $quantity ->
   *[other] { $count } 个成员
    }

journal.cli.importer.count.message = { $quantity ->
   *[other] { $count } 条消息
    }

journal.cli.importer.count.mindful.session = { $quantity ->
   *[other] { $count } 次正念练习
    }

journal.cli.importer.count.night = { $quantity ->
   *[other] { $count } 个夜晚
    }

journal.cli.importer.count.part = { $quantity ->
   *[other] { $count } 个部分
    }

journal.cli.importer.count.pdf.document = { $quantity ->
   *[other] { $count } 个文档
    }

journal.cli.importer.count.reading = { $quantity ->
   *[other] { $count } 个读数
    }

journal.cli.importer.count.recording = { $quantity ->
   *[other] { $count } 个录音文件
    }

journal.cli.importer.count.segment = { $quantity ->
   *[other] { $count } 段
    }

journal.cli.importer.count.source.byte = { $quantity ->
   *[other] { $count } 个源字节
    }

journal.cli.importer.count.tile = { $quantity ->
   *[other] { $count } 段
    }

journal.cli.importer.count.total.page = { $quantity ->
   *[other] 共 { $count } 页
    }

journal.cli.importer.count.warning = { $quantity ->
   *[other] { $count } 条警告
    }

journal.cli.importer.count.workout = { $quantity ->
   *[other] { $count } 次体能训练
    }

journal.cli.importer.desktop.exe.no.parent = 当前可执行文件没有父目录

journal.cli.importer.desktop.missing.sibling = 缺少同级可执行文件 { $path }

journal.cli.importer.embedded.body.refusal = Apple Health 导出和 Oura 数据由电脑上的 journal 迁入，所以没有迁入任何内容。

journal.cli.importer.error.apple.inspect = 无法查看 Apple Health 导出；用一份有效的导出重试

journal.cli.importer.error.facet.not.unmuted = “{ $facet }”不是你未静音的分面之一，所以没有导入任何内容。你未静音的分面：{ $enabled }

journal.cli.importer.error.facet.scope = --facet 只适用于音频文件、纯文本文件或身体数据导入，所以没有导入任何内容；去掉它再导入这一项

journal.cli.importer.error.facets.unreadable = 无法读取你的分面，所以没有导入任何内容：{ $error }

journal.cli.importer.error.no.facet.conflict = 参数 --no-facet：不能和参数 --facet 一起使用

journal.cli.importer.error.no.facet.scope = --no-facet 只适用于身体数据导入，所以没有导入任何内容；去掉它再导入这一项

journal.cli.importer.error.preview.failed = 无法预览导入：{ $error }

journal.cli.importer.error.stopped = 导入已停止

journal.cli.importer.error.timestamp.format = 时间戳必须是 YYYYMMDD_HHMMSS 格式

journal.cli.importer.error.timestamp.format.offset = 时间戳必须是 YYYYMMDD_HHMMSS，或带偏移的日期和时间，例如 2025-11-02T01:30:00-07:00

journal.cli.importer.error.unknown.source = 未知的导入器来源：{ $source }

journal.cli.importer.error.zone.changed.preview = 时区在预览后已改变；导入前再预览一次

journal.cli.importer.facebook.added = 已添加的项：{ $value }

journal.cli.importer.facebook.album = 添加到 Facebook 的照片

journal.cli.importer.facebook.albumpicturesadded = 仅出现在你的相册中且已导入的照片（每张都按添加到 Facebook 的日期归档）：{ $value }

journal.cli.importer.facebook.albumpicturesleft = 因你的 journal 无法判断哪些也在你的帖子中而略过的相册照片：{ $value }

journal.cli.importer.facebook.already = 之前已导入：{ $value }

journal.cli.importer.facebook.archived = 已归档的 Facebook 帖子

journal.cli.importer.facebook.chatpicturesadded = 随聊天一起导入的照片：{ $value }

journal.cli.importer.facebook.chatpicturesheld = 因照片或其消息以前已导入而未添加的聊天照片：{ $value }

journal.cli.importer.facebook.chatpicturesleft = 因你的 journal 无法确定属于哪个聊天或哪条消息而略过的聊天照片：{ $value }

journal.cli.importer.facebook.chatpicturesover = 因聊天中任意五分钟内最多只能导入 20 张而略过的照片：{ $value }

journal.cli.importer.facebook.chats = 未导入的 Messenger 聊天：{ $value }

journal.cli.importer.facebook.comment = Facebook 评论

journal.cli.importer.facebook.dated = 你为它设定的日期：{ $value }

journal.cli.importer.facebook.description = 从 Facebook 导出导入你的帖子、评论、活动和 Messenger 聊天

journal.cli.importer.facebook.edited = 首次导入后又编辑过，已保持原样：{ $value }

journal.cli.importer.facebook.event = Facebook 活动

journal.cli.importer.facebook.friend = 新的 Facebook 好友

journal.cli.importer.facebook.going = 你表示会参加

journal.cli.importer.facebook.group = 小组：{ $value }

journal.cli.importer.facebook.groupcomment = Facebook 小组评论

journal.cli.importer.facebook.groupjoin = 加入了一个 Facebook 小组

journal.cli.importer.facebook.grouppost = Facebook 小组帖子

journal.cli.importer.facebook.held = 这是你已导入过的聊天，还是这份导出中的另一个聊天？{ $value }

journal.cli.importer.facebook.heldchoose = 未回答，暂不包含

journal.cli.importer.facebook.heldlater = 还有需要向你确认的聊天，暂未包含：{ $value }。再次导入这份导出即可回答。

journal.cli.importer.facebook.heldseparate = 不是，另一个聊天

journal.cli.importer.facebook.heldthat = 是，同一个聊天：{ $value }

journal.cli.importer.facebook.heldwaiting = 在你回答之前未包含的聊天：{ $value }

journal.cli.importer.facebook.hosted = 你主办了这个活动

journal.cli.importer.facebook.html = 这份导出是 HTML 格式。重新导出你的信息，并选择 JSON 作为格式。

journal.cli.importer.facebook.inalbum = 相册：{ $value }

journal.cli.importer.facebook.media = 未导入的照片、视频和音频文件：{ $value }

journal.cli.importer.facebook.mediaonly = 这个 ZIP 里只有照片和视频。在导入视图中，先选择包含你的帖子或聊天记录的 ZIP，开始导入前再把这个 ZIP 添加进去。

journal.cli.importer.facebook.messages = 要添加的消息：{ $value }

journal.cli.importer.facebook.messagesadded = 已添加的消息：{ $value }

journal.cli.importer.facebook.messagesalready = 之前已导入的消息：{ $value }

journal.cli.importer.facebook.messagesedited = 首次导入后又编辑过的消息，已保持原样：{ $value }

journal.cli.importer.facebook.messagesundated = 因没有可用日期而未包含的消息：{ $value }

journal.cli.importer.facebook.newchats = 有消息可添加的 Messenger 聊天：{ $value }

journal.cli.importer.facebook.nothing = 这份导出中没有可导入的帖子、评论、活动或聊天。

journal.cli.importer.facebook.notyours = 你从未发言的聊天，未包含：{ $value }

journal.cli.importer.facebook.otherpage = 在其他主页或个人主页上的 Facebook 帖子

journal.cli.importer.facebook.otherpeople = 其他人在你的时间线上发布、未包含的帖子：{ $value }

journal.cli.importer.facebook.partial = 不包含无法读取的文件而继续

journal.cli.importer.facebook.picturechoice = 你帖子和相册中的照片

journal.cli.importer.facebook.picturechoicechats = 这份导出中的照片

journal.cli.importer.facebook.pictures = 未导入的照片和视频：{ $value }

journal.cli.importer.facebook.picturesadded = 随帖子一起导入的照片：{ $value }

journal.cli.importer.facebook.pictureselsewhere = 未找到的照片（可能在同一次导出的另一个 ZIP 中）：{ $value }

journal.cli.importer.facebook.picturesheld = 因帖子以前已导入而未添加的照片：{ $value }

journal.cli.importer.facebook.picturesinchats = 从你的帖子、相册以及你导入的聊天中导入照片的小尺寸副本

journal.cli.importer.facebook.picturesmissing = 因未找到而略过的照片：{ $value }

journal.cli.importer.facebook.picturesnone = 不导入

journal.cli.importer.facebook.picturesnoroom = 运行你的 journal 的电脑没有足够的可用空间来存放这些照片。腾出一些空间，或不导入照片。

journal.cli.importer.facebook.picturesonposts = 导入你帖子和相册中照片的小尺寸副本

journal.cli.importer.facebook.picturesover = 因任意五分钟内的帖子最多只能导入 20 张而略过的照片：{ $value }

journal.cli.importer.facebook.picturesposts = 导入小尺寸副本

journal.cli.importer.facebook.picturesunusable = 因过大、为动图或无法读取而略过的照片：{ $value }

journal.cli.importer.facebook.place = 地点：{ $value }

journal.cli.importer.facebook.post = Facebook 帖子

journal.cli.importer.facebook.reach = 导入多久以前的 Messenger 聊天

journal.cli.importer.facebook.reachall = 全部

journal.cli.importer.facebook.reachchoose = 选择时间范围

journal.cli.importer.facebook.reachfive = 最近 5 年

journal.cli.importer.facebook.reachnone = 不导入聊天

journal.cli.importer.facebook.reachone = 最近 1 年

journal.cli.importer.facebook.reachthree = 最近 3 年

journal.cli.importer.facebook.reaction = Facebook 心情回应

journal.cli.importer.facebook.reel = Facebook Reels

journal.cli.importer.facebook.several = 这个 ZIP 中有不止一份 Facebook 导出。把每份导出作为单独的 ZIP 导入。

journal.cli.importer.facebook.small = 包含心情回应、新好友和你加入的小组

journal.cli.importer.facebook.smallfound = 未包含的心情回应、新好友和加入的小组：{ $value }

journal.cli.importer.facebook.span = 这份导出中的日期：{ $value }

journal.cli.importer.facebook.story = Facebook 快拍

journal.cli.importer.facebook.trash = 你的 Facebook 回收站中未包含的帖子：{ $value }

journal.cli.importer.facebook.twoyou = 因聊天中有两个人与你同名而未包含的聊天：{ $value }

journal.cli.importer.facebook.undated = 因没有可用日期而未包含的项：{ $value }

journal.cli.importer.facebook.unnamed = 没有名称的聊天

journal.cli.importer.facebook.unreadable = 无法读取这些文件：{ $value }

journal.cli.importer.facebook.unrecognized = 因 journal 尚无法读取而未包含的项：{ $value }

journal.cli.importer.facebook.unsent = 已撤回的消息，未包含：{ $value }

journal.cli.importer.facebook.upcoming = 尚未发生、未包含的活动：{ $value }。以后导入较新的导出即可添加。

journal.cli.importer.facebook.who = 这些聊天中哪个名字是你的？

journal.cli.importer.facebook.whochoose = 选择你的名字

journal.cli.importer.facebook.whosure = { $value }（出现在每个聊天中）

journal.cli.importer.facebook.with = 标记的人：{ $value }

journal.cli.importer.facebook.wordless = 没有文字的消息（如图片和贴图），未包含：{ $value }

journal.cli.importer.facebook.yourname = 你在这些聊天中的名字：{ $value }

journal.cli.importer.force.day.notice = 提示：此文件的日期是 { $fresh }，上一次导入用的是 { $stored }。这次 --force 导入将使用 { $planned }。现有的段不会移动。

journal.cli.importer.force.pdf.day.notice = 提示：此文件名上的日期是 { $fresh }，上一次导入用的是 { $stored }。PDF 自己的日期可能会选定另一天。用 --timestamp 设置它的日期。现有的段不会移动。

journal.cli.importer.generic.text.complete = 通用文本导入完成：segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = 此文件里没有找到发言时间，所以按原样逐行导入为一段，时间记为导入的开始时间。

journal.cli.importer.generic.text.untimed.line2 = 如果你的转写用 journal 还不能读的方式标出时间，联系我们添加支持：{ $url }

journal.cli.importer.help.opt.archive.members = { $indent }列出一次音频存档运行的成员（与 --offset 和 --limit 一起使用）

journal.cli.importer.help.opt.archive.status = { $indent }打印一次音频存档运行的紧凑状态

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  导入包含 Ogg Opus 录音文件的文件夹，或一份 JSON 清单

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }文件夹：需要 Limitless 文件名和 --source-zone。

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }清单：{ $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }或用 local_civil 和 source_zone 表示成员的时间。

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }路径是绝对路径，或相对于清单。

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }清单里写明的时间优先于文件名。

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }支持单流单声道/立体声 Ogg Opus；其他容器不纳入。

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }保存前显示大小；--dry-run 不保存任何内容。

journal.cli.importer.help.opt.auto = { $indent }--auto                采用检测到的时间戳

journal.cli.importer.help.opt.backends = { $indent }--backends            列出可同步的导入器后端

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   确认本次运行可以保存身体数据导入器输出的敏感数据

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            启用调试日志

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  无法从文件读出日期时，跳过它（退出码 0）

journal.cli.importer.help.opt.deterministic.line2 = { $indent }而不是失败

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             显示将要导入的内容，而不写入 journal

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         把此音频或文本文件，或此次身体数据导入，归入 FACET，

journal.cli.importer.help.opt.facet.line2 = { $indent }即你未静音的分面之一，而不是让你的 journal 选择

journal.cli.importer.help.opt.facet.line3 = { $indent }（身体数据导入：使用记住的分面，也可能不归入任何分面）

journal.cli.importer.help.opt.force = { $indent }--force               再次导入。先前导入的段会保留，因此同一个录音文件会在 journal 里留下两份；身体数据来源会另建一次导入

journal.cli.importer.help.opt.help = { $indent }-h, --help            显示此帮助信息并退出

journal.cli.importer.help.opt.json.line1 = { $indent }--json                以 JSON 输出结果；存档保存会输出进度对象

journal.cli.importer.help.opt.json.line2 = { $indent }以及一个最终结果，每行一个 JSON 对象。

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         可列出的成员数量上限（默认 100，最大 1000）

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      列出可用的文件导入器

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            本次身体数据导入不归入任何分面，即使之前记住了

journal.cli.importer.help.opt.no.facet.line2 = { $indent }默认分面

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       成员列表的起始成员偏移

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    补齐音频存档中已冻结方案里尚未保存的部分

journal.cli.importer.help.opt.save = { $indent }--save                与 --sync 同用：下载并导入新文件（默认是试运行）

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       导入以下格式时必填（ics、聊天导出、image、PDF）

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    文件夹音频存档或本地日期和时间所用的时区（例如 America/New_York）

journal.cli.importer.help.opt.timestamp = { $indent }通用 .txt/.md 使用此项，或用 --auto 采用检测到的时间戳（--timestamp YYYYMMDD_HHMMSS，或带偏移的日期和时间，例如 2025-11-02T01:30:00-07:00）

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         启用详细输出

journal.cli.importer.help.options.header = 选项：

journal.cli.importer.help.positional.header = 位置参数：

journal.cli.importer.help.positional.media = { $indent }media                 音频或文本文件的路径

journal.cli.importer.help.summary = 把媒体文件导入 journal

journal.cli.importer.help.usage = usage: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.keep.added = 已添加的笔记和条目：{ $value }

journal.cli.importer.keep.additional = 在这些笔记中发现的其他详细信息：{ $value }

journal.cli.importer.keep.already = 你的 journal 里已有的笔记：{ $value }

journal.cli.importer.keep.archived = 包含已归档的笔记

journal.cli.importer.keep.calendar = 要导入日历，选择日历导入。

journal.cli.importer.keep.description = 从 Google Takeout ZIP 导入 Google Keep 笔记

journal.cli.importer.keep.keep.attachments = 保留附件的副本

journal.cli.importer.keep.labels = 这份导出中的标签：{ $value }

journal.cli.importer.keep.match = journal 应如何添加 { $value }？

journal.cli.importer.keep.media.failed = 无法读取 { $value }。你上传的文件仍然可用。

journal.cli.importer.keep.missing = 无法导入这些文件：{ $value }

journal.cli.importer.keep.no = 否

journal.cli.importer.keep.other = 这次导入未包含的其他文件夹：{ $value }

journal.cli.importer.keep.partial = 继续导入可用的笔记和附件

journal.cli.importer.keep.pending = 上一次导入尚未完成。等它结束后重试。

journal.cli.importer.keep.product = 包含 Google Keep

journal.cli.importer.keep.retained = 保留的附件原始文件：{ $value }

journal.cli.importer.keep.retention = 此选择适用于这次导入所包含笔记中的附件。journal 不会导入这个 ZIP 中的其他文件。

journal.cli.importer.keep.revision.of = 作为对 { $value } 的修改添加

journal.cli.importer.keep.separate = 作为单独的笔记添加

journal.cli.importer.keep.stale = 你的导入内容已变化。开始前先重新查看。

journal.cli.importer.keep.trash = 包含回收站中的笔记

journal.cli.importer.keep.untitled = 无标题笔记

journal.cli.importer.keep.yes = 是

journal.cli.importer.linkedin.added = 已添加的项：{ $value }

journal.cli.importer.linkedin.already = 之前已导入：{ $value }

journal.cli.importer.linkedin.article = LinkedIn 文章

journal.cli.importer.linkedin.articleundated = 导出中没有说明这篇文章的发布时间

journal.cli.importer.linkedin.badrows = 因无法读取而未包含的项：{ $value }

journal.cli.importer.linkedin.basic = 这份导出中没有帖子、评论或回应。如果你请求的是较大的数据归档，LinkedIn 会在第二封电子邮件中发送这些内容，最晚在两天后送达。把那个 ZIP 也导入，只会添加新的内容。

journal.cli.importer.linkedin.career = 你的 LinkedIn 职业档案

journal.cli.importer.linkedin.careernote = 这是你的职业档案在 { $value } 列出的内容，不是当天发生的事

journal.cli.importer.linkedin.chats = 未导入的 LinkedIn 聊天：{ $value }

journal.cli.importer.linkedin.comment = LinkedIn 评论

journal.cli.importer.linkedin.companyfollow = LinkedIn 公司关注

journal.cli.importer.linkedin.connectedwith = 在 LinkedIn 上与 { $value } 加为好友

journal.cli.importer.linkedin.connections = 新的 LinkedIn 好友：{ $value }

journal.cli.importer.linkedin.course = 已学完的 LinkedIn Learning 课程

journal.cli.importer.linkedin.description = 从 LinkedIn 导出导入你的帖子、评论、好友、活动和消息

journal.cli.importer.linkedin.drafts = 未包含的文章草稿：{ $value }

journal.cli.importer.linkedin.edited = 首次导入后又编辑过，已保持原样：{ $value }

journal.cli.importer.linkedin.endorsementgiven = 你给出的 LinkedIn 技能认可

journal.cli.importer.linkedin.endorsementreceived = 你收到的 LinkedIn 技能认可

journal.cli.importer.linkedin.event = LinkedIn 活动

journal.cli.importer.linkedin.eventnote = 列在你的 LinkedIn 活动中。导出中没有说明你是否去了。

journal.cli.importer.linkedin.facts = 在人物页面上，显示你们加为好友的时间；如果导出中有，也显示 LinkedIn 列出的职位

journal.cli.importer.linkedin.jobapplication = LinkedIn 职位申请

journal.cli.importer.linkedin.jobs = 包含你申请或收藏的职位

journal.cli.importer.linkedin.jobsfound = 未包含的你申请或收藏的职位：{ $value }

journal.cli.importer.linkedin.left = 这份导出中未打开的其他文件：{ $value }

journal.cli.importer.linkedin.listedthen = 截至 { $day }，LinkedIn 列出的是 { $value }

journal.cli.importer.linkedin.matched = 你的 journal 中与某位 LinkedIn 好友全名相同的人：{ $value }。这个数字会随你的 journal 中的人变化而变化。

journal.cli.importer.linkedin.media = 与此一起的照片或视频未导入

journal.cli.importer.linkedin.memberfollow = LinkedIn 关注

journal.cli.importer.linkedin.messagedrafts = 未包含的消息草稿：{ $value }

journal.cli.importer.linkedin.messagesadded = 已添加的消息：{ $value }

journal.cli.importer.linkedin.namelessnotes = 因导出未说明属于哪个聊天而未包含的邀请附言：{ $value }

journal.cli.importer.linkedin.newchats = 有消息可添加的 LinkedIn 聊天：{ $value }

journal.cli.importer.linkedin.nothing = 这看起来不是 LinkedIn 较大的那份数据归档。请求那一份，然后导入它的 ZIP。

journal.cli.importer.linkedin.partial = 不包含无法读取的文件而继续

journal.cli.importer.linkedin.post = LinkedIn 帖子

journal.cli.importer.linkedin.reach = 导入多久以前的 LinkedIn 消息

journal.cli.importer.linkedin.reaction = LinkedIn 回应

journal.cli.importer.linkedin.reactioncelebrate = 回应：庆祝

journal.cli.importer.linkedin.reactioncurious = 回应：好奇

journal.cli.importer.linkedin.reactionfunny = 回应：有趣

journal.cli.importer.linkedin.reactioninsightful = 回应：有见地

journal.cli.importer.linkedin.reactionlike = 回应：赞

journal.cli.importer.linkedin.reactionlove = 回应：比心

journal.cli.importer.linkedin.reactionsupport = 回应：支持

journal.cli.importer.linkedin.receivedfrom = 由 { $value } 写的关于你的内容：

journal.cli.importer.linkedin.recommendationgiven = 你写的 LinkedIn 推荐信

journal.cli.importer.linkedin.recommendationreceived = 写给你的 LinkedIn 推荐信

journal.cli.importer.linkedin.repost = LinkedIn 转发

journal.cli.importer.linkedin.savedjob = 在 LinkedIn 上收藏的职位

journal.cli.importer.linkedin.sectioncertification = 资格认证

journal.cli.importer.linkedin.sectioneducation = 教育经历

journal.cli.importer.linkedin.sectionheadline = 个性头衔

journal.cli.importer.linkedin.sectionposition = 工作经历

journal.cli.importer.linkedin.sectionproject = 项目

journal.cli.importer.linkedin.sectionpublication = 出版作品

journal.cli.importer.linkedin.sectionskill = 技能

journal.cli.importer.linkedin.sectionsummary = 简介

journal.cli.importer.linkedin.several = 这个 ZIP 中有不止一份 LinkedIn 导出。把每份导出作为单独的 ZIP 导入。

journal.cli.importer.linkedin.small = 包含回应、投票、关注、技能认可和已学完的课程

journal.cli.importer.linkedin.smallfound = 未包含的回应、投票、关注、技能认可和已学完的课程：{ $value }

journal.cli.importer.linkedin.span = 这份导出中的日期：{ $value }

journal.cli.importer.linkedin.twoyou = 因聊天中有两个个人资料都可能是你的而未包含的聊天：{ $value }

journal.cli.importer.linkedin.undated = 因没有可用日期而未包含的项：{ $value }

journal.cli.importer.linkedin.unfollowed = 后来已取消关注

journal.cli.importer.linkedin.unnamed = 因导出中没有姓名而未包含的好友：{ $value }

journal.cli.importer.linkedin.unplaced = 因时间不可信而未包含的帖子、评论、回应、投票和转发：{ $value }

journal.cli.importer.linkedin.unplacedmessages = 因导出未说明属于哪个聊天而未包含的消息：{ $value }

journal.cli.importer.linkedin.unreadable = 无法读取这些文件：{ $value }

journal.cli.importer.linkedin.upcoming = 尚未发生、未包含的活动：{ $value }。以后导入较新的导出即可添加。

journal.cli.importer.linkedin.vote = LinkedIn 投票

journal.cli.importer.mem.description = 从 Mem 导出导入你的笔记和图片

journal.cli.importer.mem.nothing = 这看起来不是 Mem 导出到电脑时生成的 ZIP。在 Mem 中开始新的导出，选择“My Computer”，然后原样导入那个 ZIP。

journal.cli.importer.mem.added = 已添加的笔记：{ $value }

journal.cli.importer.mem.span = 这些笔记的日期：{ $value }

journal.cli.importer.mem.incomplete = Mem 没能把所有内容放进这份导出。如果 ZIP 里有 export-report.md，其中会列出缺少的内容。

journal.cli.importer.mem.already = 你的 journal 里已有的笔记：{ $value }

journal.cli.importer.mem.undated = 因没有可用日期而未包含的笔记：{ $value }

journal.cli.importer.mem.unread = 因无法读取而未包含的笔记：{ $value }

journal.cli.importer.mem.recordings = 未包含的音频和视频录制文件：{ $value }

journal.cli.importer.mem.files = 未包含的其他文件：{ $value }

journal.cli.importer.mem.absent = 笔记中链接了但 ZIP 里没有的文件：{ $value }

journal.cli.importer.mem.untitled = 无标题笔记

journal.cli.importer.mem.linked = 来自链接的文件 { $value }：

journal.cli.importer.mem.collections = 合集：{ $value }

journal.cli.importer.mem.texts = 因没有笔记链接而未包含的文本文件：{ $value }

journal.cli.importer.list.desc.apple.health = 预览 Apple Health 的 export.xml 数据，不写入 journal

journal.cli.importer.list.desc.apple.journal = 来自 Apple“手记”导出的条目

journal.cli.importer.list.desc.chatgpt = 从 ChatGPT 导出导入对话

journal.cli.importer.list.desc.claude = 从 Claude 聊天导出导入对话

journal.cli.importer.list.desc.day.one = 来自 { $slot1 } { $slot2 } 导出的条目和附件

journal.cli.importer.list.desc.daylio = 来自 { $slot1 } { $slot2 } 导出的心情、活动和笔记

journal.cli.importer.list.desc.document = 导入文档，文本和栅格由工作进程提取

journal.cli.importer.list.desc.evernote = 来自 Evernote 导出的笔记

journal.cli.importer.list.desc.gemini = 从 Google Takeout 的 Gemini 或 Bard 导出导入对话

journal.cli.importer.list.desc.ics = 从 ICS 日历文件或 Google Calendar 导出 ZIP 导入日程

journal.cli.importer.list.desc.image = 导入一张图片，并用视觉描述其内容

journal.cli.importer.list.desc.journal.archive = 把导出的 journal 归档文件合并进当前 journal

journal.cli.importer.list.desc.oura = 预览 Oura API v2 JSON 文档（合成测试数据；保存功能留待后续开放）

journal.cli.importer.list.desc.strava = 来自 Strava 下载的体能训练（只读取其中的 activities.csv）

journal.cli.importer.list.header = 文件导入器：

journal.cli.importer.notes.folder.retired = 已无法直接导入笔记文件夹。到存放仓库的电脑上，在 solstone 应用中打开这项功能后，Obsidian 仓库会进入你的 journal

journal.cli.importer.oura.app.needed = 这个 journal 还没连上你在 Oura 注册的应用。先注册一个，然后在终端运行 "solstone journal importer --connect oura"，并粘贴它的 client ID 和 client secret。做法：{ $how }

journal.cli.importer.oura.app.prompt.client.id = client ID:

journal.cli.importer.oura.app.prompt.client.secret = client secret:

journal.cli.importer.oura.app.prompt.intro = 这个 journal 还没连上你在 Oura 注册的应用。要连上一个：

journal.cli.importer.oura.app.prompt.note = 它们保存在这个 journal 的设置里，并且只用于连接 Oura。在 Oura 同意之前，什么也不会保存。做法：{ $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. 在 https://developer.ouraring.com 登录并创建应用

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. 添加重定向 URI http://localhost:8765/callback

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. 在下面粘贴该应用的 client ID 和 client secret

journal.cli.importer.oura.connect.failed.browser = 这里无法打开浏览器。在 journal 所在的电脑上运行，不要通过远程会话。

journal.cli.importer.oura.connect.failed.callback = Oura 的登录会经端口 8765 回到这台电脑，但已有别的东西在用它。关掉那个，然后重新运行。

journal.cli.importer.oura.connect.failed.declined = Oura 没有连上，所以什么也没有保存。

journal.cli.importer.oura.connect.failed.exchange = Oura 没有接受这次连接，所以什么也没有保存。检查 Oura 上你的应用页面里的 client secret，然后重新运行。

journal.cli.importer.oura.connect.failed.timeout = Oura 的登录没有在五分钟内完成，所以什么也没有保存。重新运行以重试。

journal.cli.importer.plaud.begin.invalid.redirect = Plaud 回调重定向 URI 无效

journal.cli.importer.plaud.begin.loopback.bind = 无法绑定本机回调的等待连接套接字

journal.cli.importer.plaud.begin.random.failed = 生成登录标识符失败

journal.cli.importer.plaud.connect.detail.busy = 另一个登录或同步已在运行

journal.cli.importer.plaud.connect.detail.callback.invalid = 登录地址无效

journal.cli.importer.plaud.connect.detail.cancelled = 登录已取消

journal.cli.importer.plaud.connect.detail.denied = 登录未获批准

journal.cli.importer.plaud.connect.detail.exchange.failed = 无法完成登录

journal.cli.importer.plaud.connect.detail.expired = 登录尝试已超时

journal.cli.importer.plaud.connect.detail.storage = 无法把这项登录保存在这个 journal 里

journal.cli.importer.plaud.connect.done = { $provider } 已连接，你的这项登录已保存在这个 journal 里。

journal.cli.importer.plaud.connect.done.account = 已用 { $account } 账户连接 { $provider }，你的这项登录已保存在这个 journal 里。

journal.cli.importer.plaud.connect.failed = 无法连接 { $provider }：{ $detail }

journal.cli.importer.plaud.connect.next = 运行 { $command } 以立即收下录音文件，或在设置里打开每小时同步。

journal.cli.importer.plaud.connect.open = 打开这个链接，用 { $provider } 登录：

journal.cli.importer.plaud.connect.retry.url = 那不是来自 { $provider } 的登录地址。粘贴浏览器地址栏里的完整地址，或在浏览器里完成。

journal.cli.importer.plaud.connect.waiting = 正在等待 { $provider } 完成登录。如果浏览器在另一台设备上，粘贴地址栏里的最终地址，然后按回车：

journal.cli.importer.plaud.failure.audio.not.ready = 音频下载链接还没准备好；下次同步时会再试

journal.cli.importer.plaud.failure.catalogue = 获取目录失败

journal.cli.importer.plaud.failure.download = 下载失败

journal.cli.importer.plaud.failure.manifest = 导入匹配失败

journal.cli.importer.plaud.failure.pipeline = 导入失败

journal.cli.importer.plaud.failure.temporary.url = 获取下载 URL 失败

journal.cli.importer.plaud.failure.token.refused = 登录已过期或已被撤销；在设置里重新登录

journal.cli.importer.plaud.preview.complete = Plaud 同步预览完成：files={ $files }

journal.cli.importer.plaud.sync.busy = 你的 journal 已在检查 { $provider }。等它结束后重试。

journal.cli.importer.plaud.sync.missing.credential = 未配置 Plaud 凭据

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = Plaud 同步状态失败：{ $message }

journal.cli.importer.preview.chatgpt = { $messages }，来自 ChatGPT 导出

journal.cli.importer.preview.claude = { $messages }，来自 Claude 聊天导出

journal.cli.importer.preview.document.counts = { $documents }，{ $pages }

journal.cli.importer.preview.document.none = 未找到文档

journal.cli.importer.preview.document.unreadable = { $documents }，{ $pages }；{ $unreadable } 不可读（{ $failures }）

journal.cli.importer.preview.gemini = { $messages }，来自 Gemini 导出

journal.cli.importer.preview.ics.counts = { $events }，{ $attendees }

journal.cli.importer.preview.ics.no.events = 在 ICS 数据里未找到日程

journal.cli.importer.preview.ics.none = 未找到 ICS 数据

journal.cli.importer.preview.image.one = 1 张图片（{ $format }，{ $width }×{ $height }）

journal.cli.importer.registry.archive.error.and.record.failed = { $source } 导入失败：{ $error }；写入尝试记录失败：{ $record_error }

journal.cli.importer.registry.archive.missing.facts = { $source } 导入失败：缺少导入尝试 { $attempt } 的记录数据

journal.cli.importer.registry.archive.missing.provenance = { $source } 导入失败：缺少导入尝试 { $attempt } 的出处

journal.cli.importer.registry.archive.record.attempt.failed = { $source } 导入失败：写入尝试记录失败：{ $error }

journal.cli.importer.registry.archive.record.completed.failed = { $source } 导入失败：写入已完成尝试的记录失败：{ $error }

journal.cli.importer.registry.archive.record.merge.failed = { $source } 导入失败：写入合并结果的记录失败：{ $error }

journal.cli.importer.registry.attempt.superseded = { $source } 导入失败：导入尝试 { $import_id }:{ $generation } 已被取代

journal.cli.importer.registry.evernote.attachments.failed = Evernote 导入失败。{ $error }

journal.cli.importer.registry.found.nothing = { $source } 导入失败：没有找到可导入的内容

journal.cli.importer.registry.gemini.folder.unreadable = Gemini 导入失败。无法读取已保存的导出文件夹。

journal.cli.importer.registry.originals.choice.unreadable = 无法读取保留原始文件的选项。重新打开这次导入以重试。

journal.cli.importer.registry.originals.cleanup.failed = 已保存到你的 journal。无法移除多余的副本。

journal.cli.importer.registry.originals.keep.failed = 无法保留原始文件的副本。重试。

journal.cli.importer.registry.preview.failed = 导入预览失败：{ $error }

journal.cli.importer.registry.strava.discard.failed = 无法移除已暂存的 Strava 下载：{ $error }

journal.cli.importer.registry.strava.filing.failed = { $source } 导入失败：体能训练无法归入：{ $error }

journal.cli.importer.registry.strava.release.failed = 无法移除时间归错的体能训练记录

journal.cli.importer.registry.summary.image = 已导入 1 张图片

journal.cli.importer.registry.summary.pdf = 已导入 { $documents }

journal.cli.importer.registry.unconfirmed = { $source } 导入已保存到你的 journal，但无法确认这些条目可以搜索；再运行一次

journal.cli.importer.size.listed.moves = { $quantity ->
   *[other] 已列在活动视图上的 { $count } 次体能训练会从 { $from } 移到这次导入的分面
}

journal.cli.importer.size.recordings.across = { $recordings }，跨 { $days }

journal.cli.importer.size.skipped = { $count } 项已跳过

journal.cli.importer.skipped.already = 导入已跳过：此文件已经导入过；使用 --force 再次导入

journal.cli.importer.skipped.confirm.date = 导入已跳过：需要确认文件的日期；用 --timestamp 或 --auto 重新运行

journal.cli.importer.skipped.no.date = 导入已跳过：无法从文件读出日期；用 --timestamp YYYYMMDD_HHMMSS 指定一个

journal.cli.importer.source.archive.already.present = { $source } 导入没有合并任何内容：归档内容已经存在

journal.cli.importer.source.archive.complete = { $source } 导入完成：segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = { $source } 导入未完成：{ $detail }

journal.cli.importer.source.complete = { $source } 导入完成：entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = { $source } 导入失败：{ $detail }

journal.cli.importer.source.preview = { $source } 预览：date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = journal 导出：{ $days }，{ $entities }，{ $facets }（{ $warnings }）

journal.cli.importer.summary.conversations = 已导入 { $conversations }中的 { $messages }，涵盖 { $days }

journal.cli.importer.summary.document = 已导入 { $documents }，涵盖 { $days }，分为 { $segments }

journal.cli.importer.summary.ics.base = 已导入 { $events }，涵盖 { $days }

journal.cli.importer.summary.ics.over.limit = ；{ $count } 项未按发生的那一天列出，已超过一次导入所列出的 { $limit } 个日期

journal.cli.importer.summary.ics.reason.invalid = { $count } 项不可读

journal.cli.importer.summary.ics.reason.no.change = { $count } 项没有变更时间

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } 项在未知时区

journal.cli.importer.summary.ics.skipped = ；{ $skipped } 项未按发生的那一天列出（{ $reasons }）

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
    *[other] ；{ $count } 个重复系列只列出了其最近的 { $limit } 个日期
    }

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
    *[other] ；{ $count } 个重复系列只列出了其第一个日期
    }

journal.cli.importer.summary.image.none = 未找到可读的图片

journal.cli.importer.sync.available = 可用后端：{ $backends }

journal.cli.importer.sync.complete = { $backend } 同步完成：saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = 未知同步后端：{ $backend }

journal.cli.importer.text.failed = 文本导入失败：{ $error }

journal.cli.importer.text.unconfirmed = 文本导入已保存到你的 journal，但无法确认这些条目可以搜索；再运行一次

journal.cli.importer.timestamp.confirm = 检测到时间戳 { $timestamp }；用 --timestamp { $timestamp } 或 --auto 重新运行

journal.cli.oauth.callback.failure = 登录没有完成。回到你的 journal，再重试。

journal.cli.oauth.callback.success = 已登录。你可以关闭这个标签页，回到你的 journal。

journal.cli.oauth.oura.callback.allowed = 你已在 Oura 授权。你可以关闭这个标签页；连上时终端会说明。

journal.cli.oauth.oura.callback.declined = Oura 没有连上。你可以关闭这个标签页。

journal.cli.oauth.oura.callback.rejected = Oura 授权被拒绝。

journal.cli.setup.clean.changed.during.service = 移除其服务时，安装发生了变化

journal.cli.setup.clean.child.exited = 服务卸载进程已退出，退出码为 { $code }

journal.cli.setup.clean.child.exited.detail = 服务卸载进程已退出，退出码为 { $code }：{ $detail }

journal.cli.setup.clean.child.timed.out = 服务卸载进程已退出，退出码为 { $code }（超时）

journal.cli.setup.clean.child.timed.out.detail = 服务卸载进程已退出，退出码为 { $code }（超时）：{ $detail }

journal.cli.setup.clean.config.invalid.toml = 配置不是有效的 TOML

journal.cli.setup.clean.config.io = 无法读取配置：{ $error }

journal.cli.setup.clean.config.missing.journal = 配置没有 journal 键

journal.cli.setup.clean.config.not.absolute = 配置中的 journal 路径不是绝对路径

journal.cli.setup.clean.config.not.string = 配置中的 journal 值不是字符串

journal.cli.setup.clean.confirm.keep.header = 不会移除：

journal.cli.setup.clean.confirm.keep.journal = { $indent }- 你的 journal：{ $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- macos 麦克风或屏幕录制权限

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/，上方标记为要移除的内容除外

journal.cli.setup.clean.confirm.keep.python = { $indent }- 残留的 pip、uv 或 pipx journal 安装

journal.cli.setup.clean.confirm.marker.absent = 不存在

journal.cli.setup.clean.confirm.service.unavailable = { $indent }服务位置不可用：{ $error }

journal.cli.setup.clean.journal.line = journal：{ $path }

journal.cli.setup.clean.no.binding = 已拒绝彻底卸载：没有已采用的安装身份

journal.cli.setup.clean.no.owned.path = 没有属于这次安装的路径

journal.cli.setup.clean.outcome.already.complete = 彻底卸载已经完成

journal.cli.setup.clean.outcome.cancelled = 已取消

journal.cli.setup.clean.outcome.complete = 彻底卸载完成：{ $removed } 已移除，{ $already_absent } 原本不存在，{ $preserved } 已保留，{ $skipped } 已跳过，{ $failed } 失败

journal.cli.setup.clean.outcome.no.eligible = 没有符合移除条件的设置文件

journal.cli.setup.clean.outcome.not.tty = 不是 tty；用 --yes 重新运行，以非交互方式继续（已取消）

journal.cli.setup.clean.outcome.service.unavailable = 服务位置不可用：{ $error }

journal.cli.setup.clean.outcome.stopped.failed = 彻底卸载在失败的步骤之后已停止

journal.cli.setup.clean.preflight.census.error = 安装身份清单无法读取：{ $error }

journal.cli.setup.clean.preflight.census.unreadable = 安装身份清单无法读取

journal.cli.setup.clean.preflight.config.mismatch = 配置中的 journal 与安装身份不一致

journal.cli.setup.clean.preflight.failed = 彻底卸载预检失败：{ $error }

journal.cli.setup.clean.preflight.overlap = 身份存储与受保护的 journal 重叠

journal.cli.setup.clean.preflight.prepared = 安装身份已准备好

journal.cli.setup.clean.readmit.failed = 移除其服务后无法再次准入该安装：{ $error }

journal.cli.setup.clean.reason.manifest.preserved = journal 清单已保留

journal.cli.setup.clean.reason.no.owned.path.known = 没有已知的属于这次安装的路径

journal.cli.setup.clean.reason.no.owned.path.platform = 此平台上没有属于这次安装的路径

journal.cli.setup.clean.reason.preserved.mark = 已保留：{ $mark }

journal.cli.setup.clean.reason.preserved.non.dir = 已保留非目录目标

journal.cli.setup.clean.reason.preserved.symlink = 已保留符号链接

journal.cli.setup.clean.reason.service.guard.mismatch = 服务或包装程序的检查条件与此次安装不符，不移除

journal.cli.setup.clean.reason.skill.foreign = 符号链接的目标不属于此次安装

journal.cli.setup.clean.reason.skill.preserved = 你自己的 skill 内容已保留

journal.cli.setup.clean.reason.skipped.after.failure = 先前失败后，这一步没有运行

journal.cli.setup.clean.reason.wrapper.cross.repo = 别名指向 { $target }，不移除

journal.cli.setup.clean.reason.wrapper.dangling = 别名悬空（目标 { $target } 缺失），不移除

journal.cli.setup.clean.reason.wrapper.foreign = 别名不是受管理的符号链接，不移除

journal.cli.setup.clean.reason.wrapper.guard.mismatch = 包装程序的检查条件与此次安装不符，不移除

journal.cli.setup.clean.reason.wrapper.unexpected = 意外的别名状态：{ $state }

journal.cli.setup.clean.reason.wrapper.unknown = 未知

journal.cli.setup.clean.reason.wrapper.worktree = 拒绝从 git worktree 执行

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall 不能与 { $flags } 一起使用

journal.cli.setup.clean.refusal.jsonl = 此版本不支持 --clean-uninstall 的 JSONL 输出。

journal.cli.setup.clean.refused = 已拒绝彻底卸载：{ $reason }

journal.cli.setup.clean.step.running = [步骤 { $step }/{ $total }] 正在卸载 { $name }…

journal.cli.setup.error.home.dir = 首次设置无法确定你的主目录

journal.cli.setup.error.refused.before.mutation = solstone journal setup: 在变更前已拒绝：{ $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in 仅在 Windows 上可用

journal.cli.setup.host.journal.binding.changed = journal 绑定已更改

journal.cli.setup.host.packaged.speech.unavailable = 安装包的语音功能验证不可用

journal.cli.setup.identity.adopted.no.marker = 已采用的记录没有采用记号

journal.cli.setup.identity.changed.retry = 更改其 journal 文件夹时，安装发生了变化；重试

journal.cli.setup.identity.executable.unavailable = 当前可执行文件不可用

journal.cli.setup.identity.finish.recovery.first = 更改 journal 文件夹前，先完成首次设置或恢复

journal.cli.setup.identity.finish.setup.first = 更改其文件夹前，先完成 journal 首次设置

journal.cli.setup.identity.foreign.artifacts = 现有的包装程序或服务产物绑定了另一次安装

journal.cli.setup.identity.generation.decimal = 安装代不是规范的十进制

journal.cli.setup.identity.generation.nonzero = 安装代必须为非零

journal.cli.setup.identity.generation.overflow = 安装代溢出

journal.cli.setup.identity.generation.range = 安装代超出范围

journal.cli.setup.identity.guard.duplicate = 重复的身份检查条件 { $field }

journal.cli.setup.identity.guard.incomplete = 产物检查条件不是完整匹配的身份

journal.cli.setup.identity.guard.invalid = 无效的身份检查条件 { $field }

journal.cli.setup.identity.guard.mismatch = 产物检查条件与身份不符

journal.cli.setup.identity.guard.missing = 身份检查条件的字段不完整

journal.cli.setup.identity.guard.root.mismatch = 产物检查条件与已准入的根不符

journal.cli.setup.identity.guarded.no.record = 现有的包装程序或服务产物已有检查条件，但身份存储里没有匹配的安装记录

journal.cli.setup.identity.home.unset = HOME 未设置

journal.cli.setup.identity.io.create.home = 创建首次设置主目录：{ $error }

journal.cli.setup.identity.legacy.manifest.invalid = 旧版清单证据格式错误或无法读取

journal.cli.setup.identity.legacy.needs.manifest = 旧版产物需要有效的无提供商 schema-v1 清单

journal.cli.setup.identity.namespace.mismatch = 命名空间记录与其根命名空间不符

journal.cli.setup.identity.no.bootstrap.evidence = 现有产物没有有效的初始准备证据

journal.cli.setup.identity.not.found = 安装身份不存在

journal.cli.setup.identity.owner.root.changed = 获取准入锁时，拥有者的根目录发生了变化

journal.cli.setup.identity.path.outside = PATH 解析到了 V2 安装之外

journal.cli.setup.identity.prepared.uninstall = 已准备的身份无法卸载

journal.cli.setup.identity.provider.app.dir = 安装提供商的基准目录没有应用程序目录

journal.cli.setup.identity.provider.parent = 安装提供商的基准目录没有父目录

journal.cli.setup.identity.record.stage.malformed = 记录阶段格式错误

journal.cli.setup.identity.record.stage.stale = 已过时的记录阶段与其名称不符

journal.cli.setup.identity.root.unavailable = 安装根目录不可用

journal.cli.setup.identity.tombstoned.no.marker = 已标记墓碑的记录没有采用记号

journal.cli.setup.identity.uncertain.artifacts = 产物绑定格式错误或不明确

journal.cli.setup.identity.windows.path.odd = Windows 路径的字节数为奇数

journal.cli.setup.identity.windows.platform.mismatch = 拥有者配置的平台与此 Windows 构建不一致

journal.cli.setup.identity.wrapper.journal.unsafe = 有效的 journal 路径无法在受管理的包装程序中安全表示

journal.cli.setup.narrate.artifacts.header = 产物：

journal.cli.setup.narrate.artifacts.none = { $indent }无

journal.cli.setup.narrate.close.finish.unix = 完成首次设置：solstone journal open /init

journal.cli.setup.narrate.close.finish.url = 完成首次设置：{ $url }/init

journal.cli.setup.narrate.close.open.unix = 打开你的 journal：solstone journal open

journal.cli.setup.narrate.close.open.url = 打开你的 journal：{ $url }

journal.cli.setup.narrate.close.skip.service.unix = 你的 journal 开始运行后，用这个命令打开：solstone journal open

journal.cli.setup.narrate.close.skip.service.url = 你的 journal 开始运行后，在 { $url } 打开它

journal.cli.setup.narrate.complete.counts = { $total } 个步骤中已完成 { $skipped } 个；已运行 { $ran } 个

journal.cli.setup.narrate.complete.installed = solstone 已安装。

journal.cli.setup.narrate.complete.set.up = solstone 已完成首次设置。

journal.cli.setup.narrate.model.recovery.direct = 模型安装没有完成。运行 { $journal } install-models --variant { $variant }，然后运行 { $journal } setup。

journal.cli.setup.narrate.model.recovery.installer = 模型安装没有完成。运行 { $journal } install-models --variant { $variant }。

journal.cli.setup.narrate.prior.clean.force = solstone journal setup 上次在 { $completed_at } 顺利完成；正在重新运行所有步骤（--force）。

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup 上次在 { $completed_at } 顺利完成；正在检查当前状态。

journal.cli.setup.narrate.prior.force.hint = 使用 --force 无条件重新运行所有步骤。

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setup 在 { $started_at } 的上次运行留下这些未完成的步骤：

journal.cli.setup.narrate.prior.incomplete.hint = 重新运行会检查状态，并重新执行未完成的步骤。

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name }（失败）

journal.cli.setup.narrate.sol.keeps.journal = 这台 Mac 上的 solstone 已经保存这个 journal，所以首次设置没有安装后台启动器。{ $line_break }如果看起来不对，运行 solstone journal doctor。

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } 失败：{ $message }

journal.cli.setup.narrate.step.running = [步骤 { $index }/{ $total }] 正在运行 { $name }…

journal.cli.setup.narrate.step.running.command = [步骤 { $index }/{ $total }] 正在运行 { $name }：{ $command }

journal.cli.setup.narrate.step.skipped = [步骤 { $index }/{ $total }] 已跳过 { $name }：{ $reason }

journal.cli.setup.parser.cwd = 无法确定当前目录：{ $error }

journal.cli.setup.parser.path.empty = { $journal_flag } 不能为空

journal.cli.setup.parser.path.encoding = { $journal_flag } 无法解析：路径不是 { $encoding }

journal.cli.setup.parser.path.resolve = { $journal_flag } 无法解析：{ $error }

journal.cli.setup.parser.port = { $port_flag } 必须在 { $range } 内（实际为 { $value }）

journal.cli.setup.parser.sign.in.encoding = 参数 { $sign_in_flag }：应为 { $on_value } 或 { $off_value }

journal.cli.setup.parser.sign.in.invalid = 参数 { $sign_in_flag }：无效选择：{ $value }（可选 { $choices }）

journal.cli.setup.parser.sign.in.repeated = 参数 { $sign_in_flag }：不能重复

journal.cli.setup.parser.timeout = 参数 { $timeout_flag }：无效的整数值

journal.cli.setup.parser.unknown = 无法识别的参数

journal.cli.setup.parser.variant = 参数 { $variant_flag }：无效选择：{ $value }（可选 { $choices }）

journal.cli.setup.path.added = 路径：已把 ~/.local/bin 加入 shell PATH

journal.cli.setup.path.added.restart = 路径：已把 ~/.local/bin 加入 shell PATH；重启你的 shell，或运行 'exec $SHELL -l' 使它生效

journal.cli.setup.path.already = 路径：~/.local/bin 已在 PATH 中

journal.cli.setup.path.manual = 路径：无法自动把 ~/.local/bin 加入 PATH；手动把这一行加到 shell rc：export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = Windows 安装包直接提供 solstone；没有安装 POSIX PATH 包装程序。

journal.cli.setup.plan.brain = 如果这台电脑能运行本机模型，将设置本机提供商途径，并在没有阻碍时对它做初始准备

journal.cli.setup.plan.doctor = 将运行：{ $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = 首次设置试运行：

journal.cli.setup.plan.heading.explain = 首次设置计划：

journal.cli.setup.plan.identity.admission = 身份准入：将在会改动状态的首次设置步骤之前运行

journal.cli.setup.plan.install.models = 将运行：{ $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }journal：{ $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }模式：{ $mode }

journal.cli.setup.plan.model.download.default = { $indent }模型下载：无首次设置时限（默认）

journal.cli.setup.plan.port = { $indent }端口：{ $value }（{ $source }）

journal.cli.setup.plan.service = 将安装并启动 journal 服务

journal.cli.setup.plan.skills.journal = 将运行：{ $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = 将运行：{ $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }Git 检出的源码：False

journal.cli.setup.plan.source.checkout.true = { $indent }Git 检出的源码：True

journal.cli.setup.plan.step.header = [步骤 { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }变体：{ $value }（{ $source }）

journal.cli.setup.plan.wrapper.unix = 将在进程内创建受管理的 solstone 包装程序和 journal 包装程序

journal.cli.setup.plan.wrapper.windows = 将跳过 POSIX 包装程序的创建；Windows 安装包直接提供这些命令

journal.cli.setup.plan.write.config = 将写入：{ $path }

journal.cli.setup.prompt.existing.journal = { $path } 已包含 journal 数据；继续？ [y/N]:

journal.cli.setup.prompt.proceed = 继续？ [y/N]:

journal.cli.setup.service.restart.exited = 服务重启已退出，退出码 { $code }

journal.cli.setup.warning.launcher.ownership = 警告：无法检查 solstone 启动器的所有权：{ $error }

journal.cli.setup.warning.manifest = 警告：无法写入首次设置清单：{ $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: 警告：未写入安装包回执：{ $error }

journal.cli.setup.wrapper.retired.note = 已移除旧版本的命令行工具；它们的备份在 ~/.local/share/solstone/setup-backups

journal.cli.setup.wrapper.skip.path = 因为选择了 --skip-path，shell 登录文件未更改

journal.cli.think.activity.blocked = 活动已阻塞

journal.cli.think.activity.body.data = 这条活动来自 { $provider } 体能训练，属于身体数据；不会再对它做后续处理。

journal.cli.think.activity.day.missing = 活动日期文件缺失：{ $path }

journal.cli.think.activity.fingerprint.failed = 无法计算活动输入的指纹

journal.cli.think.activity.malformed = 分面声明格式错误。修正后，用 { $reactivate_flag } 重试。

journal.cli.think.activity.missing = 目标分面缺失。恢复其声明后，用 { $reactivate_flag } 重试；否则重新分类源段。

journal.cli.think.activity.muted.blocked = 目标分面已静音。取消静音后，用 { $reactivate_flag } 重试被阻塞的活动。

journal.cli.think.activity.muted.retry = 目标分面已静音。取消静音以继续未完成的活动处理。

journal.cli.think.activity.owner.field.held = 活动输出已由拥有者设为保留

journal.cli.think.activity.pending = 活动重试待处理

journal.cli.think.activity.read.blocked = 无法读取分面声明。恢复访问后，用 { $reactivate_flag } 重试被阻塞的活动。

journal.cli.think.activity.read.retry = 无法读取分面声明。未完成的活动会自动重试。

journal.cli.think.activity.record.missing = 这项分类没有活动记录。修正声明后，重新处理源段。

journal.cli.think.activity.repair.required = 需要修复

journal.cli.think.activity.replaced = 目标分面已被替换。重新分类源段；旧结果不能用于替换后的分面。

journal.cli.think.activity.retry.identity = 活动工作身份不一致

journal.cli.think.activity.retry.kind = 不是活动工作

journal.cli.think.activity.retry.muted = 此活动的分面已静音

journal.cli.think.activity.routing = 修正声明，然后重新处理这个源段。

journal.cli.think.activity.row.missing = 活动行缺失：{ $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } 已落定：这条活动来自 { $provider } 体能训练，属于身体数据；不会再对它做后续处理。

journal.cli.think.activity.state = 活动状态未保存：{ $error }

journal.cli.think.activity.state.segment = { $segment }: 活动状态未保存：{ $error }

journal.cli.think.activity.work.malformed = 活动工作格式错误：{ $path }

journal.cli.think.activity.work.pending = 活动工作待处理：{ $failures }

journal.cli.think.activity.work.running = 上一次活动输入仍在运行

journal.cli.think.activity.work.unreadable = 无法读取活动工作 { $path }：{ $error }

journal.cli.think.activity.work.version = 不支持的活动工作版本

journal.cli.think.argument.integer = 参数 { $option }：无效的整数值

journal.cli.think.argument.unknown = 无法识别的参数：{ $argument }

journal.cli.think.argument.value = 参数 { $option }：需要一个参数

journal.cli.think.cancelled = 思考已取消

journal.cli.think.daily.blockers.more = { $names }，另有 { $count } 个

journal.cli.think.daily.incomplete = { $units ->
    *[other] { $blockers ->
        *[other] { $phase }（{ $units } 个每日单元未到终态；还剩 { $blockers } 个段阻塞项{ $details }）
    }
    }

journal.cli.think.daily.incomplete.record = { $phase }（{ $units } 个每日单元未到终态；还剩 { $blockers } 个段阻塞项{ $details }）

journal.cli.think.daily.inputs.changed = 全天处理期间原始输入发生了变化

journal.cli.think.daily.location.packet = 每日位置复用没有已存储的数据包

journal.cli.think.daily.location.read = 无法读取每日位置

journal.cli.think.daily.snapshot.changed = 每日证据在准备之前发生了变化

journal.cli.think.daily.snapshot.changed.after = 每日证据或接口约定在准备期间发生了变化

journal.cli.think.daily.snapshot.freeze = 每日输入准备：{ $error }

journal.cli.think.daily.snapshot.parent = talent 根目录没有父目录

journal.cli.think.daily.snapshot.removed = 准备期间每日 talent 被移除

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = 无效的日期 { $day }；应为 { $date_format }

journal.cli.think.health.directory = 无法读取目录 { $path }：{ $detail }

journal.cli.think.health.marker = 运行状况记号错误：{ $detail }

journal.cli.think.health.marker.atomic = 运行状况记号发布失败：{ $error }

journal.cli.think.health.marker.fingerprint = 运行状况记号指纹读取失败：{ $detail }

journal.cli.think.health.marker.io = 运行状况记号在 { $path } 的 I/O 失败：{ $error }

journal.cli.think.health.marker.lock = 运行状况记号锁定失败：{ $error }

journal.cli.think.health.marker.malformed = 运行状况记号格式错误：{ $path }

journal.cli.think.health.marker.stream = 数据流运行状况记号格式错误

journal.cli.think.health.metadata = 无法读取文件元数据 { $path }：{ $detail }

journal.cli.think.health.progress.unreadable = 段进度含有无法读取的记录

journal.cli.think.health.read = journal I/O 错误：{ $detail }

journal.cli.think.health.source = 运行状况日志来源错误：{ $detail }

journal.cli.think.help = usage: { $syntax }

journal.cli.think.host.sense.missing = 托管的 Sense 执行器不可用

journal.cli.think.intent.gone = 破坏性请求已不再等待

journal.cli.think.log.activity.join = { $command }: 晚到的 { $day }/{ $segment } 已加入其未结束的活动

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } 不会推进进行中的活动状态

journal.cli.think.log.activity.replay = { $command }: 晚到的 { $day }/{ $segment } 按其数据流的日期重放

journal.cli.think.log.activity.turn = 未取得处理锁，仍推进 { $stream } 的活动状态：{ $error }

journal.cli.think.log.budget = 思考结果超出运行日志的记录上限

journal.cli.think.log.cadence.read = 加载周期状态失败：{ $error }

journal.cli.think.log.cadence.set.aside = 加载周期状态失败：已损坏的产物已搁置

journal.cli.think.log.daily.search = 每日思考前无法检查搜索工作：{ $error }

journal.cli.think.log.day.format = 日期必须为 { $date_format }

journal.cli.think.log.day.local = 无效的本地日期

journal.cli.think.log.display.metadata = 无法保存 { $path } 的显示元数据：{ $error }

journal.cli.think.log.failed = 思考运行日志 { $path } 失败：{ $detail }

journal.cli.think.log.failure.lock = 思考运行日志的失败锁已中毒

journal.cli.think.log.held.release = 无法释放 { $segment } 暂留的 { $name }：{ $error }

journal.cli.think.log.lock = 思考运行日志的锁已中毒

journal.cli.think.log.name.answers = 姓名确认：{ $answers } 项答案已更改，{ $judged } 项活动已重新判断，其中 { $changed } 项有变更，另有 { $waiting } 项等待处理

journal.cli.think.log.provider = { $left ->
    *[other] 思考提供商不可用；{ $left } 段等待下次运行
    }

journal.cli.think.log.provider.record = 思考提供商不可用；{ $left } 段等待下次运行

journal.cli.think.log.reconciliation = 重试核对失败：{ $error }

journal.cli.think.log.segment.turn = 未取得处理锁，仍对 { $day }/{ $segment } 进行思考：{ $error }

journal.cli.think.log.work.discovery = work discovery: pass took { $elapsed } ms over { $inspected } of { $days } days; ranked { $handed } tasks for the queue

journal.cli.think.markdown.entities = Sense 实体

journal.cli.think.markdown.entity = { $kind } — { $name } (role={ $role }, source={ $source }) — { $context }

journal.cli.think.markdown.object.both = { $frames ->
    *[other] { $photos ->
        *[other] { $class }：在 { $frames } 帧和 { $photos } 张照片中
    }
    }

journal.cli.think.markdown.object.both.maximum = { $frames ->
    *[other] { $photos ->
        *[other] { $class }：在 { $frames } 帧和 { $photos } 张照片中，同时最多 { $most } 个
    }
    }

journal.cli.think.markdown.object.frames = { $frames ->
    *[other] { $class }：在 { $frames } 帧中
    }

journal.cli.think.markdown.object.frames.maximum = { $frames ->
    *[other] { $class }：在 { $frames } 帧中，同时最多 { $most } 个
    }

journal.cli.think.markdown.object.photos = { $photos ->
    *[other] { $class }：在 { $photos } 张照片中
    }

journal.cli.think.markdown.object.photos.maximum = { $photos ->
    *[other] { $class }：在 { $photos } 张照片中，同时最多 { $most } 个
    }

journal.cli.think.markdown.objects = 物体

journal.cli.think.markdown.partial.counts = 已排除：{ $details }

journal.cli.think.markdown.partial.input = 已排除：有些输入放不下。这个结果是根据输入的一部分写成的。

journal.cli.think.markdown.partial.story = 这个故事，以及与它一同保存的内容，是根据活动的一部分写成的，不是全部。

journal.cli.think.markdown.quotes = 引语

journal.cli.think.markdown.sense.entities = ### 实体

journal.cli.think.markdown.sense.facets = ### 分面

journal.cli.think.markdown.sense.record = ## Sense：{ $kind }

journal.cli.think.markdown.sense.speakers = **说话人：** { $names }

journal.cli.think.markdown.speaker = 说话人 { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · 终端

journal.cli.think.markdown.terminal.notice = 你的终端里显示的文字。这说明当时可见的内容，不是你读过、输入过或做过的事。遮盖密码和其他机密只是尽力而为；你在屏幕描述中排除的内容不会从这些文字中移除。

journal.cli.think.markdown.topics = 话题

journal.cli.think.outcome.completed = { $command }: { $count } 个已完成

journal.cli.think.outcome.failed = { $command }: { $count } 个失败

journal.cli.think.phase.daily.prerequisites = 每日工作等待所依赖的段处理完成

journal.cli.think.phase.exit = 退出码 { $code }

journal.cli.think.phase.segment.prerequisites = 段前提条件已变化

journal.cli.think.plan.activity.count = 段：{ $segments }

journal.cli.think.plan.activity.empty = 没有与活动类型 '{ $kind }' 匹配的智能体

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] 日期 { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }（刷新）
    *[ordinary] 日期 { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
    }

journal.cli.think.plan.activity.missing = 在 { $day } 的分面 '{ $facet }' 中找不到活动 { $activity }

journal.cli.think.plan.activity.type = 类型：{ $kind }

journal.cli.think.plan.cadence = 日期 { $day }：周期智能体

journal.cli.think.plan.cadence.fire = { $segments ->
    *[other] { $activities ->
        *[other] 触发 { $name }，窗口：{ $segments } 段，{ $activities } 个活动
    }
    }

journal.cli.think.plan.cadence.fire.record = 触发 { $name }，窗口：{ $segments } 段，{ $activities } 个活动

journal.cli.think.plan.cadence.idle = 无操作 { $name }：自上次周期运行以来没有新工作

journal.cli.think.plan.cadence.skip = 跳过 { $name }：间隔未到（{ $seconds } 秒 < { $minutes } 分钟）

journal.cli.think.plan.day = 日期 { $day }

journal.cli.think.plan.day.refresh = 日期 { $day }（刷新）

journal.cli.think.plan.day.segment = 日期 { $day } 段 { $segment }

journal.cli.think.plan.day.segment.refresh = 日期 { $day } 段 { $segment }（刷新）

journal.cli.think.plan.empty.cadence = 时间表没有提示词：{ $cadence }

journal.cli.think.plan.empty.weekly = 时间表没有提示词：{ $weekly }

journal.cli.think.plan.flush = 日期 { $day } { $flush_flag } 段 { $segment }

journal.cli.think.plan.flush.empty = 没有符合写完暂存数据条件的智能体

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] gen  { $name }
    *[agent] agent  { $name }
    }

journal.cli.think.plan.idle = 空闲段：只写存根（除非 { $refresh_flag }）

journal.cli.think.plan.orchestrator = Sense 编排器（线性）：

journal.cli.think.plan.post.indexer = 后阶段：{ $command }

journal.cli.think.plan.post.stats = 后阶段：{ $command }

journal.cli.think.plan.pre = 前阶段：{ $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = 优先级 { $priority }：

journal.cli.think.plan.reprocess = { $count ->
    *[other] 日期 { $day }：重新处理 { $count } 段
    }

journal.cli.think.plan.reprocess.record = 日期 { $day }：重新处理 { $count } 段

journal.cli.think.plan.schedule.empty = 时间表没有提示词：{ $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = 跳过 { $name }，没有活动：{ $facets }

journal.cli.think.plan.state = 活动状态机：按段更新

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name }（{ $kind }/{ $format }）（已存在）：非空闲时始终运行
    [new] { $step }. { $name }（{ $kind }/{ $format }）（新）：非空闲时始终运行
    *[plain] { $step }. { $name }（{ $kind }/{ $format }）：非空闲时始终运行
    }

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name }（{ $kind }/{ $format }）（已存在）：如果有语音转写（不会阻塞这段的处理）
    [new] { $step }. { $name }（{ $kind }/{ $format }）（新）：如果有语音转写（不会阻塞这段的处理）
    *[plain] { $step }. { $name }（{ $kind }/{ $format }）：如果有语音转写（不会阻塞这段的处理）
    }

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name }（{ $kind }/{ $format }）（已存在）：如果 { $recommend_screen_record }
    [new] { $step }. { $name }（{ $kind }/{ $format }）（新）：如果 { $recommend_screen_record }
    *[plain] { $step }. { $name }（{ $kind }/{ $format }）：如果 { $recommend_screen_record }
    }

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name }（{ $kind }/{ $format }）（已存在）：必需
    [new] { $step }. { $name }（{ $kind }/{ $format }）（新）：必需
    *[plain] { $step }. { $name }（{ $kind }/{ $format }）：必需
    }

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name }（{ $kind }/{ $format }）（已存在），如果有音频嵌入向量
    [new] { $step }. { $name }（{ $kind }/{ $format }）（新），如果有音频嵌入向量
    *[plain] { $step }. { $name }（{ $kind }/{ $format }），如果有音频嵌入向量
    }

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] gen  { $name }/{ $facet }（已存在）
    [generator_new] gen  { $name }/{ $facet }（新）
    [generator_plain] gen  { $name }/{ $facet }
    [agent_existing] agent  { $name }/{ $facet }（已存在）
    [agent_new] agent  { $name }/{ $facet }（新）
    *[agent_plain] agent  { $name }/{ $facet }
    }

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] gen  { $name }（已存在）
    [generator_new] gen  { $name }（新）
    [generator_plain] gen  { $name }
    [agent_existing] agent  { $name }（已存在）
    [agent_new] agent  { $name }（新）
    *[agent_plain] agent  { $name }
    }

journal.cli.think.plan.total = { $total ->
    *[other] 总计：{ $total } 个智能体
    }

journal.cli.think.plan.total.record = 总计：{ $total } 个智能体

journal.cli.think.plan.weekly = 日期 { $day }：每周智能体

journal.cli.think.preflight.disk = 你的 journal 所在磁盘的空间已用尽（{ $detail }）。修复：在该磁盘上腾出空间，然后重新启动你的 journal。

journal.cli.think.preflight.held = { $reason }：{ $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }；使用受监督路径，或正常停止该进程

journal.cli.think.preflight.held.unavailable = { $reason }：{ $owner }；使用受监督路径，或正常停止当前进程

journal.cli.think.priority.environment = 无效的工作优先级：{ $error }

journal.cli.think.priority.syntax = 无效的工作优先级；应为 1–6 档，并有一个来源时间

journal.cli.think.repair.segment.missing = 缺少修复段

journal.cli.think.reprocess.record = 无法保存重新处理的结果：{ $error }

journal.cli.think.retry.activity.changed = 活动重试权限已变化

journal.cli.think.retry.activity.released = 活动已不再被搁置

journal.cli.think.retry.daily.changed = 每日重试权限已变化

journal.cli.think.retry.daily.missing = 缺少每日权限

journal.cli.think.retry.daily.released = 每日单元已不再被暂留

journal.cli.think.retry.daily.terminal.missing = 缺少每日终态记录

journal.cli.think.retry.daily.unresolved = 每日重试仍未解决

journal.cli.think.retry.daily.unused = 每日写入程序未消耗重试权限

journal.cli.think.retry.day.mismatch = 重试日期不一致

journal.cli.think.retry.evidence.missing = 缺少重试证据

journal.cli.think.retry.permission.changed = 重试权限已变化

journal.cli.think.retry.raw.coordinate.invalid = 无效的原生重试坐标

journal.cli.think.retry.raw.coordinate.utf8 = 非 UTF-8 的重试坐标

journal.cli.think.retry.raw.fingerprint.invalid = 原生失败输入的指纹格式错误

journal.cli.think.retry.raw.handler.missing = 原生失败没有处理程序

journal.cli.think.retry.raw.header.incomplete = 原生处理标头不完整

journal.cli.think.retry.raw.header.kind = 原生处理标头不是对象

journal.cli.think.retry.raw.kind = 不是原生分析

journal.cli.think.retry.raw.parent.missing = 原生输出路径没有父目录

journal.cli.think.retry.raw.permission.unused = 原生写入程序未消耗重试权限

journal.cli.think.retry.raw.receipt.changed = 原生终态回执已变化

journal.cli.think.retry.raw.receipt.missing = 缺少原生终态回执

journal.cli.think.retry.raw.receipt.unpublished = 原生写入程序尚未发布这次重试的终态回执

journal.cli.think.retry.raw.receipt.unreadable = 原生终态回执无法读取

journal.cli.think.retry.raw.record.malformed = 原生处理记录格式错误

journal.cli.think.retry.raw.released = 原生输出不再暂留

journal.cli.think.retry.raw.schema.unknown = 原生处理模式未被识别

journal.cli.think.retry.raw.source.invalid = 原生失败没有安全的源文件名

journal.cli.think.retry.raw.source.mismatch = 原生失败来源与其输出不匹配

journal.cli.think.retry.segment.changed = 段的重试权限已更改

journal.cli.think.retry.talent.disabled = 暂留的 talent 已不再启用

journal.cli.think.retry.talent.dispatch = 无法调度暂留的 talent

journal.cli.think.retry.talent.segment.missing = 段已不存在

journal.cli.think.retry.talent.skipped = 无法重试暂留的 talent

journal.cli.think.routing.log.malformed = 无法从格式错误的运行状况日志读取路由恢复

journal.cli.think.routing.source.invalid = 保留的路由来源无效

journal.cli.think.segment.ambiguous = { $count ->
    *[other] 不明确的段 { $day }/{ $segment }：{ $count } 条数据流共用此名称
    }

journal.cli.think.sense.complete = 批处理已完成

journal.cli.think.sense.config.concurrency = sense: { $handler }.{ $setting } 无效；改用默认值 1

journal.cli.think.sense.config.read = sense: journal 配置不可用：{ $error }

journal.cli.think.sense.config.runtime = sense: { $handler }.{ $setting } 无效；改用默认值 { $seconds } 秒

journal.cli.think.sense.conflict = { $sense_batch_flag } 与 { $options } 不兼容

journal.cli.think.sense.day = { $sense_batch_flag } 需要 { $day_flag }

journal.cli.think.sense.day.missing = 找不到日期目录：{ $path }

journal.cli.think.sense.deferred = { $quantity ->
    *[other] 批处理已延后：{ $deferred } 个处理程序（共 { $ran } 个）正在等待；未完成的文件将重试
    }

journal.cli.think.sense.dry.empty = 没有找到未处理的文件

journal.cli.think.sense.dry.would.process = { $quantity ->
    *[other] 将处理 { $count } 个文件（{ $breakdown }）：
    }

journal.cli.think.sense.error.delete = 无法删除 { $path }：{ $error }

journal.cli.think.sense.error.deleted.dirty = 重新处理已移除 { $path }，但无法将日期 { $day } 持久保存需要重新处理的标记：{ $detail }

journal.cli.think.sense.error.failed = { $failed } 个失败，共 { $ran } 个已运行

journal.cli.think.sense.error.held = 日期 { $day } 的 sense 批处理租约被另一个进程持有

journal.cli.think.sense.error.join = sense 工作进程未能正常停止

journal.cli.think.sense.error.lease = sense 批处理租约错误：{ $error }

journal.cli.think.sense.error.runtime = 批处理 callosum 运行时不可用

journal.cli.think.sense.error.scan = 无法扫描 { $path }：{ $error }

journal.cli.think.sense.error.timeout = sense 批处理在 { $duration } 后超时

journal.cli.think.sense.files = { $quantity ->
    *[other] 找到 { $count } 个未处理的文件要处理（{ $extensions }）
    }

journal.cli.think.sense.interrupted.write = 将 { $event } 事件写入 { $path } 失败：{ $error }

journal.cli.think.sense.lease.skip = 日期 { $day } 的 sense 批处理租约已被持有；正在跳过批遍历

journal.cli.think.sense.nothing = 在 { $path } 中没有找到未处理的文件

journal.cli.think.sense.priority.encoding = { $variable } 含有无效的 UTF-8

journal.cli.think.sense.processing.day = { $quantity ->
    *[other] 正在处理日期 { $day } 的文件，使用 { $jobs } 个并发任务
    }

journal.cli.think.sense.processing.segment = { $quantity ->
    *[other] 正在处理日期 { $day } 的文件（段：{ $segment }），使用 { $jobs } 个并发任务
    }

journal.cli.think.sense.refused = sense 批处理被拒绝：{ $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
    *[other] 已删除 { $count } 个输出文件
    }

journal.cli.think.sense.reprocess.deleted.file = 已删除：{ $path }

journal.cli.think.sense.reprocess.dry.empty = 没有要删除的文件

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
    *[other] 将删除 { $count } 个输出文件：
    }

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
    *[other] 已保留 { $count } 份在“排除其他声音”开启之前生成的转写：关闭该选项才能重新处理它们
    }

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
    *[other] 已保留 { $count } 个在“排除其他声音”开启时生成的输出文件：它们不会被重新处理
    }

journal.cli.think.sense.retry.changed = 原生重试输入已更改

journal.cli.think.sense.retry.handler = 未知的原生重试处理程序

journal.cli.think.sense.retry.kind = 此次重试不是原生分析

journal.cli.think.sense.retry.mismatch = 原生失败处理程序与其来源不匹配

journal.cli.think.sense.worker.authority = { $handler } 的启动授权未受管理

journal.cli.think.sense.worker.deferred = 已延后（退出码 { $code }）

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } 退出 { $code }

journal.cli.think.sense.worker.failed = 失败（退出码 { $code }）

journal.cli.think.sense.worker.launch = { $handler } 派生失败

journal.cli.think.sense.worker.launch.failed = sense: { $handler } 启动失败：{ $error }

journal.cli.think.sense.worker.log.tail = sense: 处理程序诊断 log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: 处理程序诊断 log={ $log } 无法读取：{ $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } 以 0 退出，输出未完成（分析输出不完整）：{ $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } 以 0 退出，但没有普通文件输出：{ $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } 以 0 退出，输出未完成（{ $reason }）：{ $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } 以 0 退出，但没有可读输出 { $path }：{ $error }

journal.cli.think.sense.worker.pool = { $handler } 进程池不可用

journal.cli.think.sense.worker.program.executable = { $handler } 调度程序 current_exe 失败：{ $error }

journal.cli.think.sense.worker.program.missing = { $handler } 调度程序缺失：{ $path }

journal.cli.think.sense.worker.program.nonexecutable = { $handler } 调度程序不可执行：{ $path }

journal.cli.think.sense.worker.program.nonregular = { $handler } 调度程序不是文件：{ $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: process-tree-not-reaped handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: 受管终止失败 handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } 在 { $seconds } 秒后超时（watchdog_timeout）

journal.cli.think.sense.worker.watchdog = 看门狗或进程等待失败

journal.cli.think.settle.save = 活动落定状态未保存：{ $error }

journal.cli.think.updated.capability = 补处理能力在此平台上不可用

journal.cli.think.updated.conflict = { $updated_flag } 与 { $options } 不兼容

journal.cli.think.updated.io = 补处理 I/O 在 { $path } 失败：{ $error }

journal.cli.think.updated.marker = 补处理记号错误：{ $error }

journal.cli.think.updated.path = 补处理 journal 路径错误：{ $error }

journal.cli.think.updated.state = 补处理状态格式错误：{ $detail }

journal.cli.think.usage.error = usage: { $syntax }{ $line_break }{ $command }: error: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } 与 { $segment_flag }、{ $segments_flag } 和 { $flush_flag } 不兼容

journal.cli.think.validation.activity.requires.day = { $activity_flag } 需要 { $day_flag }

journal.cli.think.validation.activity.requires.facet = { $activity_flag } 需要 { $facet_flag }

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } 与 { $segment_flag }、{ $segments_flag }、{ $activity_flag }、{ $flush_flag } 和 { $weekly_flag } 不兼容

journal.cli.think.validation.daily.only = { $daily_only_flag } 需要 { $day_flag }，且不能与另一种思考模式同时使用

journal.cli.think.validation.facet.requires.activity = { $facet_flag } 需要 { $activity_flag }

journal.cli.think.validation.flush.incompatible = { $flush_flag } 与 { $segments_flag } 和 { $refresh_flag } 不兼容

journal.cli.think.validation.flush.requires.segment = { $flush_flag } 需要 { $segment_flag }

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 与多工作进程的 { $segments_flag } 不兼容；将 { $jobs_flag } 设为正的上限，或将 { $segment_workers_flag } 设为 1

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } 不能与 { $activity_flag } 同时使用

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } 与 { $refresh_flag } 不兼容

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } 需要 { $activity_flag }

journal.cli.think.validation.repair.segment = { $repair_segment_flag } 需要 { $day_flag } 和 { $segment_flag }，且不能与另一种思考模式同时使用

journal.cli.think.validation.retry.unit = { $retry_unit_flag } 需要 { $day_flag } 和 { $retry_cause_flag }，且不能同时使用另一种思考模式

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } 必须在 1 和 32 之间

journal.cli.think.validation.segments.incompatible = { $segments_flag } 与 { $segment_flag } 和 { $facet_flag } 不兼容

journal.cli.think.validation.settle.incompatible = { $settle_flag } 与 { $segment_flag }、{ $segments_flag }、{ $activity_flag }、{ $flush_flag }、{ $refresh_flag }、{ $weekly_flag } 和 { $cadence_flag } 不兼容

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } 与 { $segment_flag }、{ $segments_flag }、{ $activity_flag } 和 { $flush_flag } 不兼容

journal.cli.think.validation.work.intent = { $work_intent_flag } 需要一次从头开始的每日请求

journal.cli.think.wait.cortex = cortex 等待失败：{ $error }

journal.cli.think.wait.failed = 等待失败：{ $error }

journal.cli.transcribe.audio.directory = 音频文件必须位于段目录（{ $pattern }）中，但父目录是：{ $parent }

journal.cli.transcribe.audio.format = 不支持的音频格式：{ $extension }。支持的格式：{ $formats }

journal.cli.transcribe.audio.missing = 找不到音频文件。{ $line_break }  已尝试绝对路径：{ $absolute }{ $line_break }  已尝试 journal 相对路径：{ $relative }

journal.cli.transcribe.backend.choice = 参数 { $backend_flag }：无效选择：'{ $backend }'（从 { $choices } 中选择）

journal.cli.transcribe.backend.duplicate = 参数 { $backend_flag }：只能指定一次

journal.cli.transcribe.batch.day = { $count ->
    *[other] { $verb }：{ $count } 个日期无法读取
    }

journal.cli.transcribe.batch.day.record = { $verb }：{ $count } 个日期无法读取

journal.cli.transcribe.batch.failed = 转写：{ $failed } 个失败

journal.cli.transcribe.claim.input.cancelled = 处理输入的验证已取消

journal.cli.transcribe.claim.input.changed.commit = 处理输入在发布前已更改

journal.cli.transcribe.claim.input.changed.open = 处理输入在打开时已更改

journal.cli.transcribe.claim.input.changed.read = 处理输入在读取时已更改

journal.cli.transcribe.claim.input.no.attempt = 此输入缺少输出尝试记录

journal.cli.transcribe.claim.input.not.file = 处理输入不是普通文件

journal.cli.transcribe.claim.lock.invalid = 无效的持久锁项 { $name }

journal.cli.transcribe.claim.lock.missing = 持久锁的父目录缺失：{ $path }

journal.cli.transcribe.claim.lock.mode = 持久锁项的权限模式为 { $mode }，预期 600：{ $path }

journal.cli.transcribe.claim.lock.namespace = 获取期间持久锁项已更改：{ $path }

journal.cli.transcribe.claim.lock.parent.changed = 获取期间持久锁的父目录已更改：{ $path }

journal.cli.transcribe.claim.parent.missing = 缺少父目录

journal.cli.transcribe.claim.root.absent = journal 根目录不存在

journal.cli.transcribe.claim.root.absolute = journal 根目录必须是绝对路径

journal.cli.transcribe.claim.root.ancestor = 规范 journal 根目录含有非 UTF-8 上级目录

journal.cli.transcribe.claim.root.canonical.absolute = 规范 journal 根目录不是绝对路径

journal.cli.transcribe.claim.root.changed = 获取期间 journal 来源已更改

journal.cli.transcribe.claim.root.component = 规范 journal 根目录没有最终路径组件

journal.cli.transcribe.claim.root.directory = journal 根目录不是目录

journal.cli.transcribe.claim.root.invalid = 无效的 journal 根目录 { $path }：{ $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = 不支持的 journal 根目录 { $path }：{ $detail }

journal.cli.transcribe.claim.segment.not.covered = 这些输出尝试未涵盖此段

journal.cli.transcribe.claim.target.name = 缺少锁目标名称

journal.cli.transcribe.config.backend = journal 配置中的 { $key } 无效；从以下选择一个：{ $backends }

journal.cli.transcribe.error.asset.absent = 无法找到非空的模型资源 { $asset }；已搜索 { $paths }

journal.cli.transcribe.error.asset.digest = 模型资源 { $asset } 在 { $path } 的 { $code_sha256 } 为 { $actual }，预期 { $expected }

journal.cli.transcribe.error.asset.executable = 无法确定当前可执行文件：{ $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } 未提供非空的模型资源 { $asset }

journal.cli.transcribe.error.audio.budget = 已解码样本上限 { $limit } 已超出：{ $path }

journal.cli.transcribe.error.audio.corrupt = 音频输入已损坏 { $path }：{ $detail }

journal.cli.transcribe.error.audio.empty = 音频输入为空：{ $path }

journal.cli.transcribe.error.audio.ffmpeg = { $code_ffmpeg } 处理 { $path } 时出错：{ $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    *[other] { $flushed ->
        *[other] 重采样器对 { $path } 写完暂存数据，在 { $iterations } 次迭代后未收敛（已写出 { $flushed } 个样本；{ $remaining } 个仍延迟）
    }
    }

journal.cli.transcribe.error.audio.io = { $code_i_o } 处理 { $path } 时出错：{ $error }

journal.cli.transcribe.error.audio.sample.rate = 无效的 { $code_wav } 采样率：{ $rate }

journal.cli.transcribe.error.audio.samples = 未从 { $path } 解码出音频样本

journal.cli.transcribe.error.audio.sidecar.create = 无法创建 { $code_f32le } 配套文件 { $path }：{ $error }

journal.cli.transcribe.error.audio.sidecar.sync = 无法同步 { $code_f32le } 配套文件 { $path }：{ $error }

journal.cli.transcribe.error.audio.sidecar.write = 无法写入 { $code_f32le } 配套文件 { $path }：{ $error }

journal.cli.transcribe.error.audio.stream = { $path } 中没有音频数据流

journal.cli.transcribe.error.audio.wav.size = { $samples ->
    *[other] WAV 数据过大，无法放入 { $riff_u32 } 字段：{ $samples } 个样本
    }

journal.cli.transcribe.error.backend.memory = 没有可行的 { $code_stt } 后端（可用内存：{ $available }，本机下限：{ $floor }）

journal.cli.transcribe.error.backend.platform = { $code_stt } 后端在此主机平台上不可用：{ $backend }

journal.cli.transcribe.error.cancelled = 嵌入式转写在发布前已取消

journal.cli.transcribe.error.claim = 无法获取 { $path } 的转写所有权：{ $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = 机密音频处理已停用

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = 机密通路阻止 { $code_stt } 后端 { $backend }；原始音频必须留在本机

journal.cli.transcribe.error.confidential.failure = 机密转写 { $reason }：{ $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = 托管的 { $code_stt } 返回了 { $code_http } { $status }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = 托管的 { $code_stt } 返回了 { $code_http } 401

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = 机密准入探测失败

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = 机密证明通道尚未就绪

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = 机密端点没有凭据

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = 机密通路没有机密 { $code_byo } 端点

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = 机密通路已不再活跃

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = 某个词条为空

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = 某个词条缺少必需的键

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = 某个词条缺少 `end`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = 某个词条缺少 `start`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = 某个词条缺少 `word`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = 某个词条不是对象

journal.cli.transcribe.error.confidential.word.contract = 托管的 { $code_stt } 响应违反了详细模式的 { $code_json } 接口约定：{ $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = 响应没有 words 数组

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = 响应有文本，但没有逐词时间

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = 响应不是对象

journal.cli.transcribe.error.confidential.word.response.was.not.json = 响应不是 { $code_json }

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = 词 `{ $key }` 不是有限数（实际为 { $found }）

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = 辅助程序 { $code_json } 不是对象

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = 辅助程序响应含有无效的 { $key }

journal.cli.transcribe.error.coreml.helper.response.missing.key = 辅助程序响应缺少 { $key }

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = 辅助程序响应缺少 { $code_token_timings }

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = 辅助程序返回了转写文本，但没有 token 时间

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = 辅助程序的 token 时间塌缩后没有任何词

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = 辅助程序版本 { $code_json } 不是对象

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = 辅助程序版本响应缺少 { $field }

journal.cli.transcribe.error.coreml.missing.stderr.pipe = 缺少 { $code_stderr } 管道

journal.cli.transcribe.error.coreml.missing.stdout.pipe = 缺少 { $code_stdout } 管道

journal.cli.transcribe.error.coreml.name.reader.panicked = { $name } 读取程序严重错误中止

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = { $code_parakeet } { $code_coreml } 模型尚未安装：{ $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = { $code_parakeet } 辅助程序以 { $status } 退出

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = { $code_parakeet } 辅助程序缺失：{ $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = { $code_parakeet } 辅助程序不是文件：{ $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = { $code_parakeet } 辅助程序不可执行：{ $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = { $code_parakeet } 辅助程序已超时

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = { $code_parakeet } 辅助程序在 { $seconds } 秒后超时

journal.cli.transcribe.error.coreml.publication.busy = { $code_parakeet } { $code_coreml } 发布锁正忙

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = token 时间必须是对象

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = 设备必须是其中之一：{ $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } 仅支持 linux 和 windows

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = { $code_parakeet } 辅助程序尚未就绪。

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = 响应有文本，但没有逐词时间

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = 逐词时间含有无效数值

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = 逐词时间的文本为空

journal.cli.transcribe.error.input.inspect = 无法查看输入 { $path }：{ $detail }

journal.cli.transcribe.error.orphan = 无法移除孤立的 { $code_npz } { $path }：{ $detail }

journal.cli.transcribe.error.payload.parent = 转写目的地没有父目录

journal.cli.transcribe.error.process.admission = 托管启动准入失败：{ $reason }

journal.cli.transcribe.error.process.capability = 主机能力不可用：{ $needed }

journal.cli.transcribe.error.process.command = 无法用空命令启动进程

journal.cli.transcribe.error.process.confirm = pid { $pid } 的派生后确认失败：{ $error }

journal.cli.transcribe.error.process.explicit = 此授权并非显式无主

journal.cli.transcribe.error.process.identity = 无法获取 PID 为 { $pid } 的子进程身份（含其启动时间）

journal.cli.transcribe.error.process.log = 准备运行日志失败：{ $error }

journal.cli.transcribe.error.process.output = 子进程输出不可用

journal.cli.transcribe.error.process.spawn = 派生子进程失败：{ $error }

journal.cli.transcribe.error.process.terminate = 终止子进程失败：{ $error }

journal.cli.transcribe.error.process.unowned.reason = { $code_explicitlyunowned } 的原因必须非空

journal.cli.transcribe.error.speaker.analysis = 说话人分析失败：{ $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = 完整转写语句没有有效的 { $field }

journal.cli.transcribe.error.terminal.payload = 无法准备终态转写载荷：{ $detail }

journal.cli.transcribe.error.terminal.payload.path = 无法准备或移除终态转写载荷 { $path }：{ $detail }

journal.cli.transcribe.error.terminal.request = 无法序列化终态转写写入程序的请求：{ $detail }

journal.cli.transcribe.error.transcript.payload = 无法准备转写载荷：{ $detail }

journal.cli.transcribe.error.transcript.payload.path = 无法准备或移除转写载荷 { $path }：{ $detail }

journal.cli.transcribe.error.transcript.request = 无法序列化转写写入程序的请求：{ $detail }

journal.cli.transcribe.error.vad.contract.exit = { $code_vad } 辅助程序接口约定错误（退出码 { $code }）：{ $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = { $code_vad } 辅助程序接口约定错误（退出码 { $code }）：{ $detail }：{ $stderr }

journal.cli.transcribe.error.vad.contract.signal = { $code_vad } 辅助程序接口约定错误（无退出码）：{ $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = { $code_vad } 辅助程序接口约定错误（无退出码）：{ $detail }：{ $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = 无法创建 { $code_vad } 输入目录：{ $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = 无法移除 { $code_vad } 输入目录：{ $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = 无法移除 { $code_vad } 输入目录：输入仍在使用

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = 无法发送 { $code_vad } 请求：{ $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = 无法序列化 { $code_vad } 请求：{ $error }

journal.cli.transcribe.error.vad.error.empty = { $code_vad } 错误响应为空

journal.cli.transcribe.error.vad.error.many = { $code_vad } 错误响应包含多于一行

journal.cli.transcribe.error.vad.error.utf8 = { $code_vad } 错误响应不是 { $code_utf_8 }：{ $error }

journal.cli.transcribe.error.vad.helper = { $code_vad } 辅助程序 { $reason }（退出码 { $code }）：{ $detail }

journal.cli.transcribe.error.vad.launch.failed = 无法启动 { $code_vad } 辅助程序 { $path }：{ $detail }

journal.cli.transcribe.error.vad.response.empty = { $code_vad } 响应为空

journal.cli.transcribe.error.vad.response.many = { $code_vad } 响应包含多于一行

journal.cli.transcribe.error.vad.response.utf8 = { $code_vad } 响应不是 { $code_utf_8 }：{ $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = { $code_vad } 错误响应缺少模式、原因或详细信息

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = { $code_vad } 错误响应必须是对象

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = { $code_vad } 错误响应违反其模式

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = { $code_vad } 错误响应不是 { $code_json }：{ $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_vad } 辅助程序的 { $code_stdin } 不可用

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = { $code_vad } 辅助程序终止时没有退出码

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = { $code_vad } 响应的模式未知

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = { $code_vad } 响应没有布尔值 { $code_has_speech }

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = { $code_vad } 响应没有非空的 { $field }

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = { $code_vad } 响应没有非负有限的 { $field }

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = { $code_vad } 响应没有语音数组

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = { $code_vad } 响应必须是对象

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = { $code_vad } 响应不是 { $code_json }：{ $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = { $code_vad } 语音条目的结束早于开始

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = { $code_vad } 语音条目没有有效的 { $field } 样本索引

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = { $code_vad } 语音条目必须是对象

journal.cli.transcribe.error.vad.wait.failed = 无法等待 { $code_vad } 辅助程序：{ $detail }

journal.cli.transcribe.error.vad.write = 无法写入 { $code_vad } 输入：{ $detail }

journal.cli.transcribe.error.voice.wait = 仅保留你的声音的转写正在等待：{ $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = 有上限的辅助程序的准入未在截止时间前完成

journal.cli.transcribe.error.windows.blocked = { $detail }；先前辅助程序的清理阻止准入：{ $blockers }

journal.cli.transcribe.error.windows.cancelled = 有上限的辅助程序已取消

journal.cli.transcribe.error.windows.cleanup = { $detail }；返回时清理未完成：{ $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }；返回时清理未完成：{ $cleanup }；先前辅助程序的清理阻止准入：{ $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = 有上限的辅助程序的清理准入存在争用

journal.cli.transcribe.error.windows.cleanup.pending = 更早的有上限的辅助程序的清理阻止准入

journal.cli.transcribe.error.windows.current.directory.not.directory = 有上限的辅助程序的当前目录不是目录

journal.cli.transcribe.error.windows.current.directory.outside.package = 有上限的辅助程序的当前目录位于其软件包根目录之外

journal.cli.transcribe.error.windows.current.directory.unavailable = 有上限的辅助程序的当前目录无法得到规范路径

journal.cli.transcribe.error.windows.deadline.exceeded = 有上限的辅助程序未在截止时间前完成

journal.cli.transcribe.error.windows.executable.not.file = 有上限的辅助程序的可执行文件不是普通文件

journal.cli.transcribe.error.windows.executable.outside.package = 有上限的辅助程序的可执行文件位于其软件包根目录之外

journal.cli.transcribe.error.windows.executable.unavailable = 有上限的辅助程序的可执行文件无法得到规范路径

journal.cli.transcribe.error.windows.input.limit.exceeded = 有上限的辅助程序的输入超出其声明的字节上限

journal.cli.transcribe.error.windows.input.write.failed = 有上限的辅助程序的输入写入程序失败

journal.cli.transcribe.error.windows.io.worker.start.failed = 有上限的辅助程序的 { $stream } { $code_i_o } 工作进程无法启动

journal.cli.transcribe.error.windows.job.not.quiescent = 有上限的辅助程序完成时无法确认 Windows 作业对象中的进程都已退出

journal.cli.transcribe.error.windows.launch.failed = 有上限的辅助程序在取得受管子进程的身份之前失败

journal.cli.transcribe.error.windows.launch.finalization.failed = 原生启动收尾失败：{ $detail }

journal.cli.transcribe.error.windows.missing.system.root = 有上限的辅助程序的环境必须包含非空的 { $code_systemroot }

journal.cli.transcribe.error.windows.output.limit.exceeded = 有上限的辅助程序的 { $stream } 输出已超出其声明的字节上限

journal.cli.transcribe.error.windows.output.read.failed = 有上限的辅助程序的 { $stream } 输出读取失败

journal.cli.transcribe.error.windows.package.root.unavailable = 有上限的辅助程序的软件包根目录无法得到规范路径

journal.cli.transcribe.error.windows.path.environment.refused = 有上限的辅助程序的环境不得包含 { $code_path }

journal.cli.transcribe.error.windows.path.not.representable = 有上限的辅助程序的路径无法表示为受管 Windows 命令使用的路径

journal.cli.transcribe.error.windows.process.observation.failed = 有上限的辅助程序的进程观测失败

journal.cli.transcribe.error.windows.zero.limit = 有上限的辅助程序的 { $stream } 字节上限必须非零

journal.cli.transcribe.error.windows.zero.timeout = 有上限的辅助程序的时限必须非零

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } 不在一天之内

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } 与形状不符

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } 过大

journal.cli.transcribe.error.writer.cancelled = 转写发布在准入前被取消

journal.cli.transcribe.error.writer.destination = 目的地已存在：{ $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } 必须是 { $code_float32_le }

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration 和 noisy 必须一起提供

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = { $code_durations_s } 的数量与形状不符

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } 必须是有限的 { $code_f32 } 值

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = encoder 必须非空

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } 必须是布尔值

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } 必须是有限数

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } 必须是字符串

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } 必须是数组

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } 必须是整数

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } 必须是无符号整数

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = 标头数字必须是有限数

journal.cli.transcribe.error.writer.id.range = id 必须在 { $code_1_i32_max } 内

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = 无效的 { $code_f32 } 载荷数据块

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } 和 { $code_npz_path } 必须是共用主文件名的同级文件

journal.cli.transcribe.error.writer.missing.required.field.key = 缺少必填字段 { $key }

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_s } 在 { $code_noisy_rms } 存在时为必填

journal.cli.transcribe.error.writer.npz.cancelled = 已取消

journal.cli.transcribe.error.writer.npz.count = { $code_npz } 的成员数量不符合预期

journal.cli.transcribe.error.writer.npz.members = { $code_npz } 的成员与转写配套文件接口约定不符

journal.cli.transcribe.error.writer.npz.missing = { $code_npz } 成员 { $name } 缺失

journal.cli.transcribe.error.writer.npz.parent = npz 目的地没有父目录

journal.cli.transcribe.error.writer.npz.readback = { $code_npz } 成员 { $name } 写入后读回的内容不一致

journal.cli.transcribe.error.writer.output.path.has.no.parent = 输出路径没有父目录

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = 输出路径必须非空

journal.cli.transcribe.error.writer.payload.finite = 嵌入向量载荷在第 { $row } 行、第 { $column } 列不是有限数

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } 必须是 { $code_raw_f32le_row_major_v1 }

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = 载荷大小与 { $code_byte_count } 不符

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = 缺少先前的 jsonl 数据快照

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = 缺少先前的 npz 数据快照

journal.cli.transcribe.error.writer.prior.restore.refused = 先前的恢复被拒绝

journal.cli.transcribe.error.writer.private.stage.is.missing = 私有暂存缺失

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = 私有转写副本与已暂存文件不一致

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = 私有转写 jsonl 缺失

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = 舍入后的标头数字不是 { $code_json } 可表示的

journal.cli.transcribe.error.writer.schema = 未知模式：{ $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } 必须是对象

journal.cli.transcribe.error.writer.shape.byte.count.overflows = 形状字节数超出上限

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = 形状必须是 { $code_row_count_256 }

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = 形状的行数过大

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence_multi_fraction } 必须与 { $code_speaker_evidence } 一同提供

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence_version } 必须与 { $code_speaker_evidence } 一同提供

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = 说话人必须是字符串、整数、null 或缺失

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_speech_loud_windows } 在 { $code_loud_windows } 为正时为必填

journal.cli.transcribe.error.writer.stage.path.already.exists = 暂存路径已存在

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = 暂存路径是符号链接

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = 暂存路径不是私有目录

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = 已过时的 npz 文件的取消链接操作被拒绝

journal.cli.transcribe.error.writer.statement = 转写语句 { $index }：{ $detail }

journal.cli.transcribe.error.writer.statement.duplicate = 转写语句 { $index } 与 id { $id } 重复

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = 此语句 ID 不是有效的转写语句 ID

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = 转写语句 ID 超出 { $code_i32 }

journal.cli.transcribe.error.writer.statement.id.missing = 转写语句 { $index } 缺少 id

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = { $code_statement_ids } 的数量与形状不符

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = 转写语句 ID 必须唯一

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = 转写语句文本实际读到的长度短于去除首尾空白后应有的长度

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = 转写语句文本不是有效的 { $code_utf_8 }

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = 文本必须是非空字符串

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } 必须为非负

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } 若存在则必须为 true

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = 预期版本 { $expected }，实际为 { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = { $field } 缺失

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } 必须是有限数

journal.cli.transcribe.error.writer.turn.invalid = { $code_speaker_turn_evidence } 无效：{ $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = 范围 { $index } 的 { $code_end_s } { $end_s } 超出 { $code_audio_duration_s } { $audio_duration_s }

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = 范围 { $index } 含有意外的键

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = 范围 { $index } 是完全重复项

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = 范围 { $index } 是颠倒的：{ $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = 范围 { $index } 必须是对象

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = 范围 { $index } 的 { $code_start_s } 必须为非负

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = 范围必须是数组

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = 范围必须已排序：范围 { $index } 顺序不对

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = 说话人各轮发言证据含有意外的键

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = 说话人各轮发言证据必须是对象

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = 版本必须是字符串

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = 中央目录 extra 位于 { $extra_at }：{ $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = 中央目录标头位于 { $central_header_start }：{ $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = 中央目录名称位于 { $name_at }：{ $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = 中央目录记录超出归档文件

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = 中央目录签名位于 { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = { $code_cp437 } 标量

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = 已置旗标的名称不是 { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = 本地标头位于 { $header_start }：{ $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = 本地签名位于 { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = 原始中央目录条目与 ZIP 索引列出的条目不一致

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = 原始中央目录成员从 ZIP 索引中丢失

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = ZIP 索引列出的中央目录位置重复

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = unicode 路径 extra 的 crc 不匹配

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = unicode 路径 extra 不是 { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = unicode 路径 extra 过小

journal.cli.transcribe.error.writer.zip.unproved = zip 成员 { $index } 的名称未经证明：{ $detail }

journal.cli.transcribe.error.writer.zip.unreadable = zip 归档文件无法读取：{ $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = zip 成员名称冲突：{ $name }

journal.cli.transcribe.feed.failure = 无法将 { $path } 的说话人写入候选池：{ $detail }

journal.cli.transcribe.feed.parse = 解析转写失败：{ $detail }

journal.cli.transcribe.feed.pool.lock = 说话人候选池锁定失败：{ $detail }

journal.cli.transcribe.feed.pool.read = 读取说话人候选池失败：{ $detail }

journal.cli.transcribe.feed.pool.width = 候选池质心向量维数不匹配

journal.cli.transcribe.feed.pool.write = 写入说话人候选池失败：{ $detail }

journal.cli.transcribe.feed.read = 读取转写失败：{ $detail }

journal.cli.transcribe.feed.unreadable = 无法读取已完成的转写或嵌入向量

journal.cli.transcribe.file.failed = { $file }：转写失败（{ $reason }）；详细信息：{ $output }

journal.cli.transcribe.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }使用可插拔的 { $stt } 和原生说话人分析来转写音频文件{ $line_break }{ $line_break }位置参数：{ $line_break }  { $input }            journal 段目录中音频文件的路径，例如{ $line_break }                        { $sample }{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }批量转写你的 journal 中所有{ $line_break }                        尚未处理的音频段{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }重新处理文件，覆盖已有输出{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        { $stt } 要使用的后端（优先于配置项，{ $line_break }                        也优先于按资源情况自动选定的默认值）{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }启用详细输出{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }启用调试日志

journal.cli.transcribe.installation.capability.mismatch = 安装代能力与当前安装不符

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: 不支持的平台

journal.cli.transcribe.installation.grant.kind = 意外的安装代授予种类

journal.cli.transcribe.installation.grant.required = 已认证的安装代授予缺失或重复

journal.cli.transcribe.installation.helper.parent = { $helper }: 当前可执行文件没有父目录

journal.cli.transcribe.installation.id.encoding = 非 { $unicode } 安装代 ID

journal.cli.transcribe.installation.lock.kind = 安装代锁不是普通文件

journal.cli.transcribe.installation.metadata.malformed = 安装代元数据格式错误

journal.cli.transcribe.installation.metadata.partial = 安装代元数据不完整

journal.cli.transcribe.installation.metadata.required = 缺少安装代元数据

journal.cli.transcribe.installation.metadata.unverified = 安装代元数据没有已认证的启动能力

journal.cli.transcribe.installation.obsolete = 过时的 { $windows } 安装代描述符记号

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = 安装代启动出处与此根目录不符

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = 非 { $unicode } 安装代令牌

journal.cli.transcribe.owner.running = 你的 journal 正在运行，并会自行转写录下的文件。改用 "{ $import }" 导入录下的文件。

journal.cli.transcribe.owner.stopped = 你的 journal 未在运行。用 "{ $up }" 启动它，然后用 "{ $import }" 导入录下的文件；你的 journal 会转写它。

journal.cli.transcribe.selection.conflict = { $all_flag } 和 { $input } 互斥

journal.cli.transcribe.selection.missing = 提供 { $input } 或 { $all_flag }

journal.cli.transcribe.sound.all.windows.failed = 所有音频窗的声音标注失败：{ $detail }

journal.cli.transcribe.sound.engine.absent = ced 引擎未安装

journal.cli.transcribe.sound.failed = 声音标注失败：{ $error }

journal.cli.transcribe.sound.helper.executable = ced 辅助程序二进制文件不可执行：{ $path }

journal.cli.transcribe.sound.helper.io = ced 辅助程序输入和输出失败：{ $detail }

journal.cli.transcribe.sound.helper.large = ced 响应已超过 64 MiB

journal.cli.transcribe.sound.helper.missing = ced 辅助程序二进制文件缺失：{ $path }

journal.cli.transcribe.sound.helper.parent = 当前可执行文件没有父目录

journal.cli.transcribe.sound.helper.response = ced 辅助程序响应不是有效的 JSON：{ $detail }

journal.cli.transcribe.sound.helper.spawn = ced 辅助程序无法启动：{ $detail }

journal.cli.transcribe.sound.helper.unresolved = ced 辅助程序尚未解析：{ $detail }

journal.cli.transcribe.sound.helper.windows = CED 需要 Windows 主机调用方

journal.cli.transcribe.sound.package.platform = 不支持的 CED 平台 { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = Windows CED 软件包验证需要 Windows 运行时

journal.cli.transcribe.sound.prepare = 声音标注无法准备音频：{ $error }

journal.cli.transcribe.sound.probe.helper.unexpected = ced 探测辅助程序返回了意外的响应：{ $response }

journal.cli.transcribe.sound.probe.unexpected = ced 探测返回了意外的响应：{ $response }

journal.cli.transcribe.sound.schema = 声音标注返回了意外的响应模式

journal.cli.transcribe.sound.unsupported = 声音标注器已停用：ced 资源文件在 { $os }/{ $arch } 上不受支持

journal.cli.transcribe.sound.window.count = 声音标注返回了意外的音频窗数量

journal.cli.transcribe.sound.window.ok = 声音标注返回了缺少 { $field } 字段的音频窗

journal.cli.transcribe.sound.windows.launch = CED 辅助程序启动失败：{ $error }

journal.cli.transcribe.sound.windows.library = 请求指定的 CED 库与已签名软件包不符

journal.cli.transcribe.sound.windows.package.bin = 正在运行的可执行文件不在软件包 bin 目录中

journal.cli.transcribe.sound.windows.package.member = 已签名的 CED 应用载荷拒绝 { $member }：{ $error }

journal.cli.transcribe.sound.windows.package.parent = 正在运行的可执行文件没有包含它的目录

journal.cli.transcribe.sound.windows.package.root = 软件包的 bin 目录没有软件包根目录

journal.cli.transcribe.sound.windows.probe = CED 辅助程序返回了无效的探测响应

journal.cli.transcribe.sound.windows.root = { $variable } 未设置

journal.cli.transcribe.sound.windows.signed = Windows CED 需要已签名的软件包辅助程序及其声明的命令

journal.cli.transcribe.stage.confidential.cap = 音频为 { $seconds }s，将发送 { $bytes } 字节；机密 STT 最多接受 { $limit } 字节

journal.cli.transcribe.stage.confidential.verification.clear = 未能清除 { $path } 的机密转写验证：{ $error }

journal.cli.transcribe.stage.confidential.verification.record = 未能保存 { $path } 的机密转写验证：{ $error }

journal.cli.transcribe.stage.embedded.missing.draft = 逐段识别时缺少转写草稿暂存队列

journal.cli.transcribe.stage.embedded.range.missing = 缺少合并后的一轮发言范围

journal.cli.transcribe.stage.embedded.scratch = 无法创建内嵌转写的临时目录：{ $error }

journal.cli.transcribe.stage.output.parent = 转写路径没有父目录

journal.cli.transcribe.stage.owner.deleted.unrecorded = 已删除“排除其他声音”处理前的原始录音，但未能保存删除事件

journal.cli.transcribe.stage.owner.helper.outdated = 说话人分析辅助程序的版本太旧，无法提供重叠范围或说话人的发言轮次

journal.cli.transcribe.stage.owner.not.deleted = 本次未删除“排除其他声音”处理前的原始录音：{ $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = 在“说话人”中保存声音，或关闭 { $setting }

journal.cli.transcribe.stage.owner.save.to.finish = 在“说话人”中保存声音，以完成这段已过滤的录音的处理

journal.cli.transcribe.summary = { $processed } 已处理，{ $skipped } 已跳过（已经转写）

journal.cli.transcribe.summary.deferred = { $processed } 已处理，{ $skipped } 已跳过（已经转写），{ $deferred } 已延后（提供商未就绪，将重试）

journal.cli.transcribe.summary.deferred.failed = { $processed } 已处理，{ $skipped } 已跳过（已经转写），{ $deferred } 已延后（提供商未就绪，将重试），{ $failed } 失败

journal.cli.transcribe.summary.failed = { $processed } 已处理，{ $skipped } 已跳过（已经转写），{ $failed } 失败

journal.cli.transcribe.usage.error = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: error: { $message }

journal.cli.setup.retarget.config.unreadable = 无法读取已保存的 journal 设置：{ $error }
journal.cli.setup.retarget.rollback.failed = 首次设置失败，且无法还原之前保存的 journal 绑定：{ $error }

journal.cli.client.error.port.closed = 此端口的本地访问已关闭。使用运行 journal 的账户，确认选中了正确的 journal，然后取消设置 { $variable } 并重试。

journal.cli.backup.restore.begun.backup.not.found = 恢复失败：先前的恢复中途停止了，而它正在复制的备份不在你输入的存储位置。如果第一次输入了存储详细信息，输入相同的详细信息；如果没有输入，运行 `solstone journal recovery retry`。或者新建一个 journal，并在首次设置时选择恢复。

journal.cli.backup.skipped.turning.off = 你的备份正在关闭并删除，因此未运行此操作。

journal.cli.backup.destination.refused.setup.cut.short = 那里之前的设置中途中断，无法完成。改用存储桶里的空文件夹。没有保存任何内容。

journal.cli.backup.enable.refused.auth.failed = 目的地拒绝了凭据。什么都没有开启。

journal.cli.backup.enable.refused.bucket.not.found = 这些凭据无法按该名称打开存储桶。检查备份库中的存储桶名称。什么都没有开启。

journal.cli.backup.enable.refused.locked = 那里的备份正忙。稍后重试。什么都没有开启。

journal.cli.backup.enable.refused.other = 无法打开目的地。检查备份库和凭据，然后重试。什么都没有开启。

journal.cli.backup.enable.refused.repository.key.refused = 那里已经有备份，你的恢复密钥无法打开它。选择另一个目的地。什么都没有开启。

journal.cli.backup.enable.refused.setup.cut.short = 那里之前的设置中途中断，无法完成。改用存储桶里的空文件夹。什么都没有开启。

journal.cli.backup.enable.refused.timeout = 目的地没有及时响应。检查备份库和凭据，然后重试。什么都没有开启。

journal.cli.backup.existing.enable = 备份仍处于关闭状态。要使用那份备份，运行 { $command_enable } { $use_existing_backup_flag }。

journal.cli.backup.existing.lead = 你的 journal 在那里已有一份备份。如果使用它，新副本会添加到其中的现有副本里。如果另一台电脑上的 journal 副本也备份到那里，两台电脑会共享同一份备份：在任意一台上关闭并删除备份，都会把两台的备份一并删除。

journal.cli.backup.existing.switch = 没有保存任何内容。要使用那份备份，带上 { $confirm_new_repository_flag } { $use_existing_backup_flag } 再运行一次。

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
   *[other] { $count } 个录制文件无法从你的备份读取
}

journal.cli.backup.offload.restore.step.unreadable = 再次运行相同的恢复命令。如果仍未能全部恢复，获取帮助。在全部恢复前，让备份保持原样：不要关闭它或更改目的地。它可能留着未恢复内容的唯一副本。

journal.cli.backup.paused = 备份已暂停，因此什么都没有运行。运行 `{ $resume }` 即可重新开始。

journal.cli.backup.prune.busy = 正在运行备份检查或其他清理，因此本次未运行。稍后重试。

journal.cli.backup.prune.damaged = 检查发现你的备份已损坏，因此清理已暂留。针对此问题获取帮助，并在此之前让备份保持原样：不要关闭它或更改目的地。

journal.cli.backup.run.failure.not.turned.on.in.portal = 备份失败：加密备份未在服务门户中打开。

journal.cli.backup.run.taken.over = 备份失败：你的 journal 的另一个副本接管了加密备份，因此这里已关闭。

journal.cli.backup.step.check.storage = 如果你的存储或凭据已更改，在你的 journal 中选择“更改目的地”。其他情况获取帮助。

journal.cli.backup.step.find.storage = 检查你的存储桶和文件夹是否还在。如果已移动，在你的 journal 中选择“更改目的地”。如果已消失，先获取帮助，再设置新的备份。

journal.cli.backup.step.if.this.stays = 如果问题仍在，获取帮助。

journal.cli.backup.step.link.again = 如果这是你 journal 的旧副本，停止它，不要关联。否则，在你的 journal 中打开备份并选择“设置备份”重新关联。如果 sol pbc 不再留着你的旧备份，这会开始新的备份。如果关联再次被拒绝，获取帮助。

journal.cli.backup.step.support = 获取帮助：{ $support_link }

journal.cli.backup.step.try.by.hand = 运行 `{ $command_run }` 重试。如果再次出现，获取帮助。

journal.cli.backup.step.turn.on.in.portal.then.try = 在那里打开它，然后在你的 journal 中选择“立即备份”。加密备份停止 30 天后，sol pbc 会删除它保存的备份。

journal.cli.backup.teardown.question.command = 要关闭备份并一并删除以上全部内容，运行：{ $command }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] 新的音频存档运行：{ $run_id }
    [resume] 已继续音频存档运行：{ $run_id }
   *[unchanged] 音频存档运行，没有剩余内容需要保存：{ $run_id }
}

journal.cli.importer.audio.archive.left.out.count = { $reason }：{ $count }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] 无法使用该文件
    [unreadable] 无法读取该文件
    [unsupported] 已损坏，或不是本次导入可用的文件类型
    [changed] 首次读取后文件已更改
    [bad_duration] 录音为空
    [unsettled_time] 开始时间未知
    [nonexistent_local_time] 开始时间被时钟调整跳过
    [conflicting_evidence] 开始时间不一致
    [interval_conflict] 与另一段录音重叠
    [held_by_existing_run] 已在另一次运行中
    [duplicate_member] 同一段录音已在本次运行中
    [published_tile] 该时间点已有保存的内容
   *[other] 其他原因
}

journal.cli.importer.audio.archive.members.included = 已纳入

journal.cli.importer.audio.archive.members.row = { $name }（{ $bytes } 字节，{ $duration } 毫秒）：{ $state }

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] 持久锁条目必须是普通文件，但它是目录：{ $path }
    [symlink] 持久锁条目必须是普通文件，但它是符号链接：{ $path }
    [fifo] 持久锁条目必须是普通文件，但它是命名管道：{ $path }
    [socket] 持久锁条目必须是普通文件，但它是套接字：{ $path }
    [reparse_point] 持久锁条目必须是普通文件，但它是 reparse point：{ $path }
   *[other] 持久锁条目不是普通文件：{ $path }
}

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] 持久锁的父路径必须是目录，但它是普通文件：{ $path }
    [symlink] 持久锁的父路径必须是目录，但它是符号链接：{ $path }
    [fifo] 持久锁的父路径必须是目录，但它是命名管道：{ $path }
    [socket] 持久锁的父路径必须是目录，但它是套接字：{ $path }
    [reparse_point] 持久锁的父路径必须是目录，但它是 reparse point：{ $path }
   *[other] 持久锁的父路径不是目录：{ $path }
}

journal.cli.transcribe.sound.helper.exit.code = ced 辅助程序已退出，退出码 { $code }：{ $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = ced 辅助程序在完成前被停止：{ $stderr }

journal.cli.transcribe.sound.helper.timeout.seconds = ced 辅助程序未在 { $seconds } 秒内退出

journal.cli.transcribe.sound.probe.helper.exit.code = ced 探测辅助程序已退出，退出码 { $code }：{ $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = ced 探测辅助程序在完成前被停止：{ $stderr }

journal.cli.backup.destination.refused.access = 存储拒绝了访问。检查存储桶名称，并确认这些凭据在该存储桶中有读取、写入和删除权限。没有保存任何内容。

journal.cli.backup.destination.refused.backup.key.refused = 存储接受了这些凭据，但你的 journal 自己的密钥无法打开那里的备份，因此没有保存任何内容。针对此问题获取帮助。

journal.cli.backup.enable.refused.access = 存储拒绝了访问。检查存储桶名称，并确认这些凭据在该存储桶中有读取、写入和删除权限。什么都没有开启。

journal.cli.backup.offload.restore.reason.auth.failed = 你的 journal 使用的密钥无法打开你的备份

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = 加密备份未在服务门户中打开，因此恢复已停止

journal.cli.backup.prune.failure.not.turned.on.in.portal = 清理失败：加密备份未在服务门户中打开。

journal.cli.backup.restore.failure.access = 恢复失败：目的地拒绝了这些凭据的访问；{ $counters }。

journal.cli.backup.restore.failure.auth.failed = 恢复失败：输入的恢复密钥无法打开这份备份；{ $counters }。

journal.cli.backup.restore.failure.bucket.not.found = 恢复失败：这些凭据无法打开备份库所指定的存储桶；{ $counters }。

journal.cli.backup.restore.failure.credentials.refused = 恢复失败：目的地拒绝了凭据；{ $counters }。

journal.cli.backup.restore.failure.locked = 恢复失败：目的地的备份正忙；{ $counters }。

journal.cli.backup.restore.failure.repo.missing = 恢复失败：目的地没有备份；{ $counters }。

journal.cli.backup.restore.failure.timeout = 恢复失败：运行时间过长，已经停止；{ $counters }。

journal.cli.backup.rotation.failure.backup.setup.changed = 在更换为新恢复密钥完成前，你的备份设置发生了变化，因此再次替换密钥无法完成此操作。运行 `{ $command_show }` 并保存新密钥，同时保留旧密钥，然后获取帮助。

journal.cli.backup.rotation.failure.credentials.refused = 轮换失败：目的地拒绝了凭据。

journal.cli.backup.rotation.failure.journal.busy = 你的 journal 的另一项更改仍在运行。稍后重试。

journal.cli.backup.rotation.failure.not.turned.on.in.portal = 轮换失败：加密备份未在服务门户中打开。

journal.cli.backup.rotation.failure.pds.recovery.bound = 无法替换你的恢复密钥，因为你的 journal 的个人数据服务器依赖它。

journal.cli.backup.rotation.failure.recovery.key.refused = 你的 journal 现有的恢复密钥无法打开这份备份，因此无法在这里替换密钥。针对此问题获取帮助。

journal.cli.backup.rotation.keys.changing = 更换为新恢复密钥未能完成。运行 `{ $command_show }` 并保存新密钥，同时保留旧密钥。再次替换密钥，用同一个新密钥完成更换。如果仍不行，获取帮助。

journal.cli.backup.rotation.keys.replaced = 运行 `{ $command_show }` 并保存显示的密钥。现在打开备份使用的是这个密钥。

journal.cli.backup.rotation.keys.unchanged = 你的恢复密钥未被替换。保留你之前保存的密钥。

journal.cli.backup.teardown.already.off = 备份已经关闭，无需再关闭。

journal.cli.client.erase.backups.unavailable.here = 错误：你的 journal 无法从备份中移除内容。传入 { $skip_backups } 可仅从你的 journal 中抹掉。

journal.cli.importer.instagram.archived = 已归档的 Instagram 帖子
journal.cli.importer.instagram.chats = 已排除的 Instagram 聊天：{ $value }
journal.cli.importer.instagram.comment = Instagram 评论
journal.cli.importer.instagram.left = 这份导出中未打开的其他文件：{ $value }
journal.cli.importer.instagram.mediaonly = 选择包含 JSON 格式 Instagram 活动的 ZIP 文件。
journal.cli.importer.instagram.newchats = 有消息可添加的 Instagram 聊天：{ $value }
journal.cli.importer.instagram.nothing = 未找到 Instagram 帖子、快拍、Reels、评论或聊天。选择包含 JSON 格式 Instagram 活动的 ZIP 文件。
journal.cli.importer.instagram.omitted = 消息中已排除的部分（如表情回应或贴纸）：{ $value }
journal.cli.importer.instagram.picturechoice = 你的帖子和快拍中的照片
journal.cli.importer.instagram.picturesinchats = 从帖子、快拍和你导入的聊天中导入照片的小尺寸副本
journal.cli.importer.instagram.picturesonposts = 从帖子和快拍中导入照片的小尺寸副本
journal.cli.importer.instagram.post = Instagram 帖子
journal.cli.importer.instagram.reach = 导入多久以前的 Instagram 聊天
journal.cli.importer.instagram.reaction = Instagram 点赞
journal.cli.importer.instagram.reel = Instagram Reels
journal.cli.importer.instagram.several = 这个 ZIP 文件中有不止一份 Instagram 导出。每次选择一份导出。
journal.cli.importer.instagram.small = 包含点赞
journal.cli.importer.instagram.smallfound = 已排除的点赞：{ $value }
journal.cli.importer.instagram.story = Instagram 快拍
journal.cli.importer.instagram.videos = 帖子、快拍和 Reels 中已排除的视频和音频：{ $value }
journal.cli.importer.telegram.actions = 已排除的 Telegram 通知（如有人加入群组）：{ $value }
journal.cli.importer.telegram.edits = 如果同一条消息有不同的措辞，你的 journal 会保留两个版本。
journal.cli.importer.telegram.extra = 你的 journal 未能识别的其他详细信息：{ $value }
journal.cli.importer.telegram.format = 在 Telegram Desktop 中将聊天导出为 JSON。选择 result.json；如果要包含照片，把导出文件夹压缩为 ZIP，再选择该 ZIP 文件。
journal.cli.importer.telegram.limits = Telegram 会排除私密聊天。部分群组和频道可能只显示你的消息。
journal.cli.importer.telegram.local = 没有时区的消息（按你的 journal 时区确定日期）：{ $value }
journal.cli.importer.telegram.loose = 如果要包含照片，把存放 result.json 的文件夹压缩为 ZIP，然后选择该 ZIP 文件。
journal.cli.importer.telegram.media = 已排除的视频、语音消息、贴纸和其他文件：{ $value }
journal.cli.importer.telegram.missingowner = 这个文件中没有可以选为你本人的发送者。尝试在导出聊天时一并包含账户信息。
journal.cli.importer.telegram.omitted = 你选择排除的照片：{ $value }
journal.cli.importer.telegram.oneside = 群组和频道（文件中只显示你的消息）：{ $value }
journal.cli.importer.telegram.other = 已排除的其他部分和文件：{ $value }
journal.cli.importer.telegram.outside = 不在导入日期范围内的消息：{ $value }
journal.cli.importer.telegram.pictures = 导入这些聊天中照片的小尺寸副本
journal.cli.importer.telegram.reach = 导入多久以前的 Telegram 聊天
journal.cli.importer.telegram.reactions = 文本中不会显示表情回应的消息：{ $value }
journal.cli.importer.telegram.unread = 你的 journal 无法读取的聊天或消息：{ $value }
journal.cli.importer.telegram.unwritten = 已排除的聊天（这个文件或之前的导入中没有你的消息）：{ $value }
journal.cli.importer.tiktok.activity = 待添加的评论和链接：{ $value }
journal.cli.importer.tiktok.chats = 已排除的 TikTok 聊天：{ $value }
journal.cli.importer.tiktok.comment = 你的评论
journal.cli.importer.tiktok.favorites = 导入你的收藏链接：{ $value }
journal.cli.importer.tiktok.fields = 你的 journal 已排除的字段：{ $value }
journal.cli.importer.tiktok.files = 已排除的其他文件，包括所有图片和视频：{ $value }
journal.cli.importer.tiktok.json = 选择来自 TikTok 的 JSON 文件或包含该文件的 ZIP 文件。如果你拿到的是文本文件，重新向 TikTok 申请你的数据并选择 JSON 格式。
journal.cli.importer.tiktok.liked = 你喜欢的视频
journal.cli.importer.tiktok.likes = 导入你喜欢的视频链接：{ $value }
journal.cli.importer.tiktok.newchats = 有消息可添加的 TikTok 聊天：{ $value }
journal.cli.importer.tiktok.outside = 已排除日期在今天之后的条目：{ $value }
journal.cli.importer.tiktok.post = 你发布的视频
journal.cli.importer.tiktok.reach = 导入多久以前的 TikTok 聊天
journal.cli.importer.tiktok.saved = 收藏
journal.cli.importer.tiktok.sections = 你的 journal 已排除的部分：{ $value }
journal.cli.importer.tiktok.several = 这个 ZIP 文件中有不止一份 TikTok 导出。每次选择一个 JSON 文件。
journal.cli.importer.tiktok.unreadable = 你的 journal 无法读取的条目：{ $value }
journal.cli.importer.tiktok.watch = 导入你的观看历史：{ $value }
journal.cli.importer.tiktok.watched = 你看过的视频
journal.cli.importer.tiktok.zone = 部分时间没有时区。你的 journal 会将这些时间视为 UTC，因此部分条目可能会落到不同的一天。
journal.cli.importer.whatsapp.dates = 这个聊天中的日期是怎么写的？
journal.cli.importer.whatsapp.held = 你以前把这个聊天导入过你的 journal 吗？{ $value }
journal.cli.importer.whatsapp.invalid = 选择从 WhatsApp 导出的单个聊天（文本文件或包含单个聊天的 ZIP 文件）。
journal.cli.importer.whatsapp.legacy = 这和你之前作为文本导入的是同一个聊天吗？如果是，匹配的消息会留在原处，没有原始发送时间。
journal.cli.importer.whatsapp.mixed = 有些日期是日在前，有些是月在前。请为所有日期选择一种顺序。日期不符合该顺序的消息会被排除。
journal.cli.importer.whatsapp.notices = 已排除的聊天通知：{ $value }
journal.cli.importer.whatsapp.omitted = 导出中缺少媒体的消息：{ $value }
journal.cli.importer.whatsapp.partial = 只能导入这个文件中的消息。更早的消息可能缺失。
journal.cli.importer.whatsapp.photos = 这个聊天附带的照片：{ $value }
journal.cli.importer.whatsapp.skipped = 不在你所选日期范围内或晚于今天的消息：{ $value }
journal.cli.importer.whatsapp.untimed = 你的 journal 中已有但缺少原始发送时间的消息：{ $value }
journal.cli.importer.whatsapp.who = 这个聊天中哪个名字是你的？
journal.cli.importer.whatsapp.zone = 这个文件没有时区。你的 journal 会使用 { $value }。

journal.cli.setup.after.logout.keeps.running = 退出登录后，你的 journal 会继续运行，并且随这台电脑启动。为此，首次设置为你的账户开启了驻留（lingering），因此你的其他后台服务也会继续运行，包括 solstone 应用。要关闭驻留：{ $command }

journal.cli.setup.after.logout.stops = 退出这台电脑的登录后，你的 journal 会停止，重启后也会保持关闭，直到你再次登录。要保持运行：{ $command }

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
        *[other] 保留了 { $count } 个这次运行不会重新生成的输出文件
    }

journal.cli.backup.step.guide = 备份无法正常工作时：{ $guide_link }

journal.cli.setup.clean.confirm.detail.clear.if.present = 若存在则清除

journal.cli.setup.clean.confirm.detail.service.check = 检查并停止正在运行的服务

journal.cli.setup.clean.confirm.detail.service.linux = 停止并停用服务

journal.cli.setup.clean.confirm.detail.service.macos = 如已加载则卸载服务，并移除其 plist 文件

journal.cli.setup.clean.confirm.detail.updates.off = 关闭自动更新

journal.cli.setup.clean.confirm.detail.windows.task = 停止并删除计划任务

journal.cli.setup.clean.confirm.header.none = { $command } 未发现此次安装有需要移除的项；以下各项都已不存在，或已标为 [{ $keep_marker }]。

journal.cli.setup.clean.confirm.header.remove = { $command } 计划移除以下标为 [{ $remove_marker }] 的项，并保留标为 [{ $keep_marker }] 的项。

journal.cli.setup.clean.confirm.label.agent.skill = 智能体 skill

journal.cli.setup.clean.confirm.label.config = 配置

journal.cli.setup.clean.confirm.label.launcher = 命令启动器

journal.cli.setup.clean.confirm.label.launcher.older = 旧版命令启动器

journal.cli.setup.clean.confirm.label.package.receipt = 软件包安装回执

journal.cli.setup.clean.confirm.label.rclone.cache = { $tool } 缓存

journal.cli.setup.clean.confirm.label.service = 后台服务

journal.cli.setup.clean.confirm.label.setup.backups = 首次设置启动器备份

journal.cli.setup.clean.confirm.label.setup.state = journal 设置状态

journal.cli.setup.clean.confirm.label.skills.lock = skill 锁文件

journal.cli.setup.clean.confirm.label.skills.state = skill 状态文件

journal.cli.setup.clean.confirm.label.update.service = 自动更新服务

journal.cli.setup.clean.confirm.label.update.timer = 自动更新定时器

journal.cli.setup.clean.confirm.label.windows.app.icon = journal 应用图标

journal.cli.setup.clean.confirm.label.windows.app.settings = journal 应用设置

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = journal 应用临时设置

journal.cli.setup.clean.confirm.label.windows.app.window = journal 应用窗口数据

journal.cli.setup.clean.confirm.label.windows.resume.entry = 登录时恢复运行项

journal.cli.setup.clean.confirm.label.windows.resume.script = 登录时恢复运行脚本

journal.cli.setup.clean.confirm.label.windows.task = 计划任务

journal.cli.setup.clean.confirm.label.windows.task.xml = 后台任务定义

journal.cli.setup.clean.confirm.label.windows.update.receipt = 更新回执

journal.cli.setup.clean.confirm.marker.keep = 保留

journal.cli.setup.clean.confirm.marker.remove = 移除

journal.cli.setup.clean.confirm.note.none = 你的 journal 本身不会受影响。如果任一步骤失败，清理会停止并跳过后续步骤；如果所有步骤都成功，此次安装会被标记为已卸载。

journal.cli.setup.clean.confirm.note.remove = 你的 journal 本身不会受影响。如果任一步骤失败，清理会停止并跳过后续步骤。

journal.cli.setup.clean.confirm.reason.journal = 属于你的 journal

journal.cli.setup.clean.confirm.reason.launcher.other = 不是此次安装的启动器

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = 随命令启动器步骤一并跳过

journal.cli.setup.clean.confirm.reason.mismatch = 安装检查不匹配

journal.cli.setup.clean.confirm.reason.not.file = 此处预期为文件

journal.cli.setup.clean.confirm.reason.not.folder = 不是普通文件夹

journal.cli.setup.clean.confirm.reason.other.install = 另一处安装仍在使用

journal.cli.setup.clean.confirm.reason.other.install.unknown = 无法检查其他安装

journal.cli.setup.clean.confirm.reason.service.step.skipped = 随后台服务步骤一并跳过

journal.cli.setup.clean.confirm.reason.skill.modified = 与此次安装的 skill 不同

journal.cli.setup.clean.confirm.reason.skill.other = 不是此次安装的 skill

journal.cli.setup.clean.confirm.reason.unverified = 无法验证此项；该步骤可能失败

journal.cli.setup.clean.confirm.reason.worktree = 在 git 工作树中已跳过

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }：{ $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }：{ $target }（{ $detail }）

journal.cli.setup.clean.confirm.target.windows.task = Windows 后台任务

journal.cli.backup.offload.restore.storage.elsewhere = 你的 journal 将 { $dates } 的部分录制内容备份到了较早的存储中。保留该存储。如果能切回该存储，你可以尝试在那里恢复这些录制内容。

journal.cli.backup.offload.restore.storage.skipped = 你的 journal 备份到较早存储中的部分录制内容未能恢复。

journal.cli.backup.offload.restore.storage.unknown = 你的 journal 无法判断 { $dates } 的部分录制内容保存在哪份备份中。在确认之前，保留所有较早的备份存储。

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
    *[other] 你的 journal 将 { $days } 个不同日期的部分录制内容备份到了较早的存储中。保留该存储。如果能切回该存储，你可以尝试在那里恢复这些录制内容。
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
    *[other] 你的 journal 无法判断 { $days } 个不同日期的部分录制内容保存在哪份备份中。在确认之前，保留所有较早的备份存储。
}

journal.cli.setup.narrate.step.warning = solstone journal setup: { $name } 警告：{ $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
    *[other] 已保留 { $count } 份暂时无法重新转写的转写。转写设置会显示它们正在等待什么。就绪后再运行一次
}

journal.cli.backup.destination.concurrent = 检查期间备份已开启，因此未保存此目的地。{ $error }

journal.cli.backup.destination.saved.unchecked = 备份目的地已保存，但你的 journal 无法检查它。{ $error }

journal.cli.importer.body.apple.space.estimate = 此次导入可能需要约 { $need } 可用空间。磁盘可用空间为 { $free }。导入仍会继续运行。

journal.cli.signin.store.locked = 运行你的 journal 的电脑上，密钥环已锁定。解锁后重试。

journal.cli.signin.store.unavailable = 你的 journal 目前无法打开其所在电脑上的密钥存储。稍后重试。

journal.cli.think.plan.muted = 因分面已静音，跳过 { $name }：{ $facets }

journal.cli.think.plan.no.active = 因为没有活跃的分面，跳过 { $name }

journal.cli.transcribe.parakeet.not.installed = Parakeet 的语音文件不在这台电脑上。使用 { $command } 下载，然后再运行一次。

journal.cli.setup.clean.confirm.label.recognition.files = 语音和文字识别文件

journal.cli.setup.clean.reason.journal.running = 你的 journal 仍在运行。退出 journal 应用；如果你是在终端中启动的，停止 journal，然后再运行一次此命令
