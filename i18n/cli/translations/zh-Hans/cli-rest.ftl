journal.cli.backfill.committed = 已提交

journal.cli.backfill.day.missing = 在 journal 里找不到 { $day } 这一天

journal.cli.backfill.days = 无法列出 chronicle 的日期：{ $error }

journal.cli.backfill.flags.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: error: argument { $flag }: 不允许与参数 { $previous } 一起使用

journal.cli.backfill.flags.missing = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: error: argument { $day_flag }: 需要一个参数

journal.cli.backfill.flags.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: error: 无法识别的参数：{ $argument }

journal.cli.backfill.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }把空的处理记录回填到卡住的、仅有标头的原生{ $line_break }{ $handlers } 输出{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }{ $date_format } 格式的日期；默认所有日期{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }用空的处理记录重写符合条件的 { $jsonl_format } 标头{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }预览符合条件的输出，不写入更改{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }启用详细输出{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }启用调试日志

journal.cli.backfill.identity.ambiguous = 名为 "{ $default_stream }" 的数据流目录无法表示为记录标识：{ $path }

journal.cli.backfill.identity.duplicate = 多个段共用流 { $stream } 的键 { $key }

journal.cli.backfill.identity.encoding = 段路径无法用 { $encoding } 表示：{ $path }

journal.cli.backfill.invalid.day = 日期应为 { $date_format } 格式

journal.cli.backfill.marker = 已标记 { $path }，但无法把 { $day } 这一天标为已更新：{ $error }

journal.cli.backfill.preview = 试运行（未写入更改）

journal.cli.backfill.segment.directory = 无法列出段目录 { $path }：{ $error }

journal.cli.backfill.segments = 无法列出 { $day } 这一天的段：{ $error }

journal.cli.backfill.stamp.changed = 无法标记 { $path }：分类后文件已改变

journal.cli.backfill.stamp.read = 无法标记 { $path }：无法重新读取文件：{ $error }

journal.cli.backfill.stamp.write = 无法标记 { $path }：写入失败：{ $error }

journal.cli.backfill.stream.directory = 无法列出流目录 { $path }：不是目录

journal.cli.backfill.stream.encoding = 段的流无法用 { $encoding } 表示：{ $path }

journal.cli.brain.arguments.invalid = { $command }: error: 无效参数

journal.cli.brain.busy = 思考正忙：已有检查正在运行

journal.cli.brain.check.config = 思考检查失败：无法读取 journal 配置：{ $detail }

journal.cli.brain.check.failure = 思考检查失败：{ $detail }

journal.cli.brain.check.fingerprint.options = 不能同时指定预期的活动指纹和要求指纹不存在

journal.cli.brain.check.key.missing = 提供商需要一个密钥，而且你的 journal 无法确认结果已保存。

journal.cli.brain.check.key.rejected = 提供商拒绝了此密钥，而且你的 journal 无法确认结果已保存。

journal.cli.brain.check.open.directory = 打开扁平目录下级项 { $path } 失败：{ $reason }

journal.cli.brain.check.random = 无法生成安全随机字节

journal.cli.brain.heading.blocked = 思考已阻塞：{ $reason }

journal.cli.brain.heading.blocked.component = 思考已阻塞：{ $reason }（{ $component }）

journal.cli.brain.heading.checking = 思考检查中：{ $reason }

journal.cli.brain.heading.checking.component = 思考检查中：{ $reason }（{ $component }）

journal.cli.brain.heading.other = 思考 { $state }：{ $reason }

journal.cli.brain.heading.other.component = 思考 { $state }：{ $reason }（{ $component }）

journal.cli.brain.heading.unhealthy = 思考无法工作：{ $reason }

journal.cli.brain.heading.unhealthy.component = 思考无法工作：{ $reason }（{ $component }）

journal.cli.brain.heading.unknown = 思考未知：{ $reason }

journal.cli.brain.heading.unknown.component = 思考未知：{ $reason }（{ $component }）

journal.cli.brain.help.refresh = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }输出 { $json_format }，而不是纯文本{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = usage: { $syntax }{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }显示此帮助信息并退出

journal.cli.brain.help.root = usage: { $syntax }{ $line_break }{ $line_break }查看当前启用的思考配置状态，并在限定时间内刷新。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }显示当前启用的思考配置状态{ $line_break }    { $refresh }在限定时间内检查当前的思考配置{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }显示此帮助信息并退出

journal.cli.brain.help.status = usage: { $syntax }{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }输出 { $json_format }，而不是纯文本

journal.cli.brain.hold.capacity = 无法确定可暂时停用的凭据数量上限

journal.cli.brain.hold.invalid.provider = 暂时停用凭据不支持此提供商

journal.cli.brain.hold.root.changed = 已准入的 journal 根目录已改变

journal.cli.brain.hold.superseded = 凭据验证已被取代

journal.cli.brain.hold.unavailable = 无法获取凭据是否已暂时停用的状态

journal.cli.brain.ready.byo = 思考已就绪：你自己的模型

journal.cli.brain.ready.byo.checked = 思考已就绪：你自己的模型，{ $age } 前已检查

journal.cli.brain.ready.byo.model = 思考已就绪：你自己的模型 { $model }

journal.cli.brain.ready.byo.model.checked = 思考已就绪：你自己的模型 { $model }，{ $age } 前已检查

journal.cli.brain.ready.local = 思考已就绪：本机思考

journal.cli.brain.ready.local.checked = 思考已就绪：本机思考，{ $age } 前已检查

journal.cli.brain.ready.local.model = 思考已就绪：本机思考 { $model }

journal.cli.brain.ready.local.model.checked = 思考已就绪：本机思考 { $model }，{ $age } 前已检查

journal.cli.brain.ready.other = 思考已就绪：{ $lane }

journal.cli.brain.ready.other.checked = 思考已就绪：{ $lane }，{ $age } 前已检查

journal.cli.brain.ready.other.model = 思考已就绪：{ $lane } { $model }

journal.cli.brain.ready.other.model.checked = 思考已就绪：{ $lane } { $model }，{ $age } 前已检查

journal.cli.brain.ready.spp = 思考已就绪：confidential processing

journal.cli.brain.ready.spp.checked = 思考已就绪：confidential processing，就绪检查于 { $age } 前

journal.cli.brain.ready.spp.model = 思考已就绪：confidential processing { $model }

journal.cli.brain.ready.spp.model.checked = 思考已就绪：confidential processing { $model }，就绪检查于 { $age } 前

journal.cli.brain.ready.unknown = 思考已就绪：未知

journal.cli.brain.ready.unknown.checked = 思考已就绪：未知，{ $age } 前已检查

journal.cli.brain.ready.unknown.model = 思考已就绪：未知 { $model }

journal.cli.brain.ready.unknown.model.checked = 思考已就绪：未知 { $model }，{ $age } 前已检查

journal.cli.brain.settlement.fingerprint.changed = 受保护的指纹密钥在验证后已改变

journal.cli.brain.settlement.publication.changed = 凭据验证在发布后已改变

journal.cli.brain.settlement.root.changed = 已准入的 journal 路径已改变

journal.cli.brain.settlement.selection.changed = 刷新期间凭据选择已改变

journal.cli.brain.settlement.unconfirmed = 凭据验证的发布未得到确认

journal.cli.brain.settlement.validation.changed = 凭据验证在刷新后已改变

journal.cli.brain.usage = usage: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = 检查中的汇总需要匹配的检查标记

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = 检查原因不是有效的组件证据

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = 组件状态与原因汇总不匹配

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = 诊断枚举值不允许

journal.cli.brain.validation.diagnostic.key.not.allowed = 诊断键不允许

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = 诊断值必须是枚举字符串

journal.cli.brain.validation.does.not.match.aggregate.state = 与 { $token_aggregate_state } 不匹配

journal.cli.brain.validation.expected.sha256.hex.string = 应为 { $token_sha_256 } 十六进制字符串

journal.cli.brain.validation.is.required.when.status.is.ok = 状态为 ok 时必填

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = 缺少通道适用的证据，且无更高优先级原因

journal.cli.brain.validation.must.be.a.non.negative.integer = 必须是非负整数

journal.cli.brain.validation.must.be.a.sha256.hex.digest = 必须是 { $token_sha_256 } 十六进制摘要

journal.cli.brain.validation.must.be.a.string = 必须是字符串

journal.cli.brain.validation.must.be.a.string.or.null = 必须是字符串或 null

journal.cli.brain.validation.must.be.an.integer = 必须是整数

journal.cli.brain.validation.must.be.an.iso8601.timestamp = 必须是 { $token_iso_8601 } 时间戳

journal.cli.brain.validation.must.be.an.object = 必须是对象

journal.cli.brain.validation.must.be.evidence.recordable = 必须可记录为证据

journal.cli.brain.validation.must.be.non.empty = 必须非空

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = { $token_aggregate_state } 就绪时必须为 null

journal.cli.brain.validation.must.be.provider.key.invalid = 必须是 { $token_provider_key_invalid }

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = { $token_aggregate_state } 未就绪时必须已设置

journal.cli.brain.validation.non.ok.evidence.requires.reason = 非 ok 证据需要原因

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted } 仅对 generate 有效

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = { $token_not_attempted } 的原因必须重复因果前提原因

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } 需要一个非 ok 前提

journal.cli.brain.validation.ok.evidence.requires.null.reason = ok 证据需要 null 原因

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = 前提续期需要 ok 或已声明的失败

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = 原因不允许用于证据组件

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = 记录汇总/原因与证据不匹配

journal.cli.brain.validation.unknown.field = 未知字段

journal.cli.brain.validation.unknown.top.level.field = 未知的顶层字段

journal.cli.brain.validation.unknown.value = 未知值

journal.cli.brain.validation.unsupported.binding.version = 不支持的绑定版本

journal.cli.brain.validation.unsupported.schema.version = 不支持的模式版本

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = 活动思考指纹不可用

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = 思考放弃原因不是可记录的证据

journal.cli.brain.writer.brain.fingerprint.changed = 思考指纹已改变

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = 思考指纹密钥不可用

journal.cli.brain.writer.brain.lane.changed = 思考通道已改变

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = 思考前提证据不安全

journal.cli.brain.writer.brain.record.changed.during.inspection = 检查期间思考记录已改变

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = 思考刷新的检查标记缺失

journal.cli.brain.writer.brain.refresh.permit.expired = 思考刷新许可已过期

journal.cli.brain.writer.brain.refresh.record.revision.changed = 思考刷新记录的修订已改变

journal.cli.brain.writer.brain.refresh.revision.changed = 思考刷新修订已改变

journal.cli.brain.writer.brain.refresh.run.id.changed = 思考刷新的运行 id 已改变

journal.cli.brain.writer.brain.runtime.failure.marker.changed = 思考运行时的失败标记已改变

journal.cli.brain.writer.configuration.rejection.changed.after.publication = 配置拒绝在发布后已改变

journal.cli.brain.writer.credential.authority.changed.during.inspection = 检查期间凭据记录已更改

journal.cli.brain.writer.credential.authority.changed.during.observation = 观察期间凭据记录已更改

journal.cli.brain.writer.credential.authority.is.not.an.object = 凭据记录不是对象

journal.cli.brain.writer.credential.authority.is.unreadable = 无法读取凭据记录

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = 无法读取凭据绑定记录：{ $error }

journal.cli.brain.writer.credential.hold.authority.changed = 凭据暂时停用记录已更改

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = 凭据暂时停用记录不是对象

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = 无法读取凭据暂时停用记录：{ $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = 凭据观测记录不是对象

journal.cli.brain.writer.credential.observation.authority.is.unreadable = 无法读取凭据观测记录

journal.cli.brain.writer.credential.observation.changed.during.refresh = 刷新期间凭据观察已改变

journal.cli.brain.writer.credential.observation.changed.during.work = 工作期间凭据观察已改变

journal.cli.brain.writer.credential.observation.identity.is.invalid = 凭据观察标识无效

journal.cli.brain.writer.credential.observation.lacks.original.binding = 凭据观察缺少原始绑定

journal.cli.brain.writer.credential.observations.are.not.an.object = 凭据观察不是对象

journal.cli.brain.writer.credential.process.state.changed.during.inspection = 检查期间凭据进程状态已改变

journal.cli.brain.writer.credential.publication.reservation.is.absent = 凭据发布预留缺失

journal.cli.brain.writer.credential.rejection.changed.after.publication = 凭据拒绝在发布后已改变

journal.cli.brain.writer.credential.rejection.changed.during.refresh = 刷新期间凭据拒绝已改变

journal.cli.brain.writer.credential.rejection.changed.during.validation = 验证期间凭据拒绝已改变

journal.cli.brain.writer.field.must.be.an.object = { $field } 必须是对象

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = 受保护的指纹密钥在拒绝后已改变

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = 准入期间受保护的指纹密钥已改变

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = 检查期间受保护的指纹密钥已改变

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = 验证期间受保护的指纹密钥已改变

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = 存在凭据绑定时，受保护的指纹密钥缺失

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = 存在凭据记录时，受保护的指纹密钥缺失

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = 受保护的指纹密钥不可用

journal.cli.brain.writer.reason.is.not.recordable.evidence = 原因不是可记录的证据

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = 被拒绝的刷新回执与其探测不匹配

journal.cli.brain.writer.rejection.receipt.root.provider.changed = 拒绝回执的根/提供商已改变

journal.cli.brain.writer.settled.credential.observation.changed.during.work = 处理期间，已确认的凭据观测记录发生更改

journal.cli.brain.writer.validation.result.does.not.match.its.credential = 验证结果与其凭据不匹配

journal.cli.brain.writer.validation.result.is.not.an.object = 验证结果不是对象

journal.cli.depict.admission = journal 进程准入失败：{ $detail }

journal.cli.depict.admission.binding.mismatch = 启动安装绑定不匹配

journal.cli.depict.admission.birth.invalid = { $linux } 进程启动记录中的 { $boot } 格式错误

journal.cli.depict.admission.birth.position = { $linux } 进程启动记录中的 { $boot } 格式错误，位于第 { $line } 行第 { $column } 列

journal.cli.depict.admission.byte.count = 启动管道返回的字节数无效

journal.cli.depict.admission.cleanup.pending = 前一次启动的 { $io } 清理仍未完成

journal.cli.depict.admission.commit.mismatch = 启动准入提交不匹配

journal.cli.depict.admission.deadline.elapsed = 启动期限已过

journal.cli.depict.admission.deadline.invalid = { $windows } 启动期限已过期或无效

journal.cli.depict.admission.descriptor.encoding = 非 { $unicode } 的 { $windows } 启动描述符

journal.cli.depict.admission.descriptor.size = { $windows } 启动描述符过大

journal.cli.depict.admission.endpoint = 无效的启动端点

journal.cli.depict.admission.entry.hosted = 托管入口处的已安装任务

journal.cli.depict.admission.entry.mismatch = 启动变体或已安装操作不匹配

journal.cli.depict.admission.frame.size = 无效的启动帧大小

journal.cli.depict.admission.grant.access = 启动句柄的访问或类型与其授权不符

journal.cli.depict.admission.grant.disk = 启动授权不是磁盘文件

journal.cli.depict.admission.grant.duplicate = 启动句柄或授权种类重复

journal.cli.depict.admission.grant.ordinary = 启动授权不是普通磁盘文件

journal.cli.depict.admission.guard.duplicate = 安装防护：身份防护 { $field } 重复

journal.cli.depict.admission.guard.encoding = 非 { $unicode } 的安装防护

journal.cli.depict.admission.guard.invalid = 安装防护：身份防护 { $field } 无效

journal.cli.depict.admission.guard.mismatch = 启动防护元组与继承的防护不同

journal.cli.depict.admission.guard.missing = 安装防护：身份防护字段不完整

journal.cli.depict.admission.handle.invalid = 无效的已转移句柄

journal.cli.depict.admission.identity.io.local.folder = 解析 { $local_data } 已知文件夹：{ $error }

journal.cli.depict.admission.identity.io.marker.clone = 克隆采纳标记：{ $error }

journal.cli.depict.admission.identity.io.marker.read = 读取采纳标记：{ $error }

journal.cli.depict.admission.identity.io.marker.stat = 获取采纳标记的文件状态失败：{ $error }

journal.cli.depict.admission.identity.io.namespace.read = 读取命名空间目录：{ $error }

journal.cli.depict.admission.identity.io.owner.open = 打开拥有者目录：{ $error }

journal.cli.depict.admission.identity.io.record.read = 读取身份记录：{ $error }

journal.cli.depict.admission.identity.io.record.stat = 获取身份记录的文件状态失败：{ $error }

journal.cli.depict.admission.identity.io.root = 规范化根目录：{ $error }

journal.cli.depict.admission.identity.io.storage.attrs = 查询存储属性：{ $error }

journal.cli.depict.admission.identity.io.storage.file = 打开存储文件：{ $error }

journal.cli.depict.admission.identity.io.storage.identity = 查询存储标识：{ $error }

journal.cli.depict.admission.identity.io.storage.lock = 锁住身份存储：{ $error }

journal.cli.depict.admission.identity.io.storage.open = 打开存储目录：{ $error }

journal.cli.depict.admission.identity.local.encoding = { $local_data } 已知文件夹的路径不是有效的 { $utf } 文本

journal.cli.depict.admission.identity.marker.content = 采纳标记的内容无效

journal.cli.depict.admission.identity.marker.missing = 已提交的记录没有采纳标记

journal.cli.depict.admission.identity.marker.orphan = 孤立的采纳标记

journal.cli.depict.admission.identity.marker.size = 采纳标记的大小无效

journal.cli.depict.admission.identity.namespace.child = 未知的命名空间子项

journal.cli.depict.admission.identity.owner.poisoned = 拥有者协调锁的状态已不可靠

journal.cli.depict.admission.identity.path.device = 不接受 { $windows } verbatim 路径和设备路径

journal.cli.depict.admission.identity.path.encoding = { $windows } 路径不是有效的 { $utf }

journal.cli.depict.admission.identity.path.escape = { $windows } 路径逃出其绝对根目录

journal.cli.depict.admission.identity.path.nul = { $windows } 路径内部含有 { $nul }

journal.cli.depict.admission.identity.path.relative = { $windows } 路径必须是完全限定路径

journal.cli.depict.admission.identity.path.server = { $windows } { $unc } 路径没有服务器

journal.cli.depict.admission.identity.path.share = { $windows } { $unc } 路径缺少共享名

journal.cli.depict.admission.identity.path.size = 路径超过 { $limit } 字节

journal.cli.depict.admission.identity.prepared = 安装身份记录已准备

journal.cli.depict.admission.identity.record.missing = 命名空间记录缺失

journal.cli.depict.admission.identity.record.size = 身份记录超出界限

journal.cli.depict.admission.identity.root.mismatch = 记录未绑定要求的根目录

journal.cli.depict.admission.identity.storage.directory = 存储路径不是目录

journal.cli.depict.admission.identity.storage.file = 存储路径不是普通文件

journal.cli.depict.admission.identity.storage.reparse = 存储路径是 reparse point

journal.cli.depict.admission.identity.tombstoned = 安装身份记录已标记为已卸载

journal.cli.depict.admission.nonce = 无效的启动端点 nonce

journal.cli.depict.admission.obsolete = 过时的 { $windows } 启动标记

journal.cli.depict.admission.offer.mismatch = 启动提议的出处不匹配

journal.cli.depict.admission.parent.mismatch = 启动服务器不是确切的直接父进程

journal.cli.depict.admission.parent.provenance = 无效的父级启动出处

journal.cli.depict.admission.peer.unverified = 启动管道的对端无法被验证为存活

journal.cli.depict.admission.process.creation = 当前 { $windows } 进程的创建 { $filetime } 不可用

journal.cli.depict.admission.process.signaled = 当前 { $windows } 进程已退出

journal.cli.depict.admission.provenance = 无效的启动出处

journal.cli.depict.admission.record.ascii = 身份记录不是 { $ascii }

journal.cli.depict.admission.record.checksum = 身份记录校验和不匹配

journal.cli.depict.admission.record.field = 身份记录 { $field } 无效

journal.cli.depict.admission.record.lines = 身份记录必须恰好有 8 行，以 { $linefeed } 分隔

journal.cli.depict.admission.record.size = 身份记录超过 { $size }

journal.cli.depict.admission.root.missing = 启动可执行文件没有安装根目录

journal.cli.depict.admission.server.mismatch = 启动管道的服务器标识不匹配

journal.cli.depict.admission.snapshot.absent = 当前进程不在父进程快照中

journal.cli.depict.admission.task.provenance = 已安装任务的出处无效

journal.cli.depict.admission.wait.complete = 等待启动 { $io } 失败：{ $error }；{ $io } 取消已完成

journal.cli.depict.admission.wait.deadline.complete = 启动期限已过；{ $io } 取消已完成

journal.cli.depict.admission.wait.deadline.incomplete = 启动期限已过；{ $io } 清理未完成并已保留

journal.cli.depict.admission.wait.incomplete = 等待启动 { $io } 失败：{ $error }；{ $io } 清理未完成并已保留

journal.cli.depict.detection.unavailable = 物体检测不可用。运行 `{ $command }` 以检查或修复 { $engine } 资源。

journal.cli.depict.detection.unavailable.windows = 物体检测不可用。修复或重新安装你的 journal。

journal.cli.depict.help = usage: { $syntax }

journal.cli.depict.metadata.invalid = 原生 depict：{ $variable } { $format } 无效

journal.cli.describe.cancelled = 描述已取消

journal.cli.describe.decode.failed = 视频解码失败：{ $path }

journal.cli.describe.deferred = 描述已延后

journal.cli.describe.deferred.reason = 描述已延后：{ $reason }

journal.cli.describe.faces.skipped = 人脸信息补充已跳过：{ $kind }

journal.cli.describe.file.encoding = 视频路径必须有 { $encoding } 文件名

journal.cli.describe.output.encode = 编码输出失败：{ $error }

journal.cli.describe.output.write = 写入输出失败：{ $error }

journal.cli.describe.path.config = 无法读取 journal 路径：{ $reason }

journal.cli.describe.path.home = 无法解析主目录：{ $reason }

journal.cli.describe.pipeline.flat.bound = 绑定的目录名已被非目录项占用

journal.cli.describe.pipeline.flat.create.flat.directory.child = 为 { $path } 创建扁平目录下级失败：{ $detail }

journal.cli.describe.pipeline.flat.normal = 名称必须是单个普通路径组件

journal.cli.describe.pipeline.flat.read.flat.directory.identity = 读取 { $path } 的扁平目录身份失败：{ $detail }

journal.cli.describe.pipeline.flat.relative = 路径必须包含至少一个可移植的普通路径组件，且只能由这类组件组成

journal.cli.describe.pipeline.flat.revalidate.flat.directory = 重新验证 { $path } 的扁平目录失败：{ $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = 获取扁平目录下级项 { $path } 的文件状态失败：{ $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = 获取已打开的扁平目录下级项 { $path } 的文件状态失败：{ $detail }

journal.cli.describe.pipeline.flat.utf8 = 该名称不是合法的 { $encoding } 文本

journal.cli.describe.pipeline.frames.failed = 全部描述帧请求失败

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }：移动后观察已安装的目的地：{ $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }：移动失败后核对安装：{ $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }：移动后重新验证安装路径：{ $detail }

journal.cli.describe.pipeline.jobs = { $flag } 必须为正数

journal.cli.describe.pipeline.merge.frame = 缺少合并帧

journal.cli.describe.pipeline.metadata.object = { $segment_meta } 必须是对象

journal.cli.describe.pipeline.ocr.coverage = 屏幕 { $ocr } 覆盖不完整；私有帧诊断写下了这段缺失

journal.cli.describe.pipeline.ocr.publication = 屏幕 { $ocr } 发布失败：{ $kind }

journal.cli.describe.pipeline.ocr.retire = 无法移除已过时的屏幕 { $ocr } 汇总：{ $kind }

journal.cli.describe.pipeline.parent = 视频没有父目录

journal.cli.describe.pipeline.progress = 描述帧窗口没有进度

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = 锚点不是 { $manager } 卷 { $guid } 路径

journal.cli.describe.pipeline.publish.changed = 已准备的发布已改变

journal.cli.describe.pipeline.publish.component = 发布目标的末级名称必须是单个普通路径组件

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = 当前目录不是合法的 { $encoding }

journal.cli.describe.pipeline.publish.destination = 发布目的地不是普通文件

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = 发布目的地已指向源文件

journal.cli.describe.pipeline.publish.destination.changed.during.publication = 发布期间目的地已改变

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = 目的路径没有普通名称组件

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = 目的地是 reparse point

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = 目的地不是普通文件

journal.cli.describe.pipeline.publish.identity = 已准备的发布身份已改变

journal.cli.describe.pipeline.publish.identity.value.out.of.range = 身份值超出范围

journal.cli.describe.pipeline.publish.install.publication.exhausted = 安装发布操作已用尽尝试次数

journal.cli.describe.pipeline.publish.leaf = 缺少发布路径的末级名称

journal.cli.describe.pipeline.publish.mode.exceeds.o = 权限模式超出 { $octal } 所能表示的范围

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = 用于移动文件的路径中间含有 { $nul }

journal.cli.describe.pipeline.publish.parent = 发布父目录缺失

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = 发布路径不是合法的 { $encoding }

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = 发布目的地与当前源文件的标识不一致

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = 已发布的目的地不是普通文件

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = 已发布目的地的名称缺失

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = 源和目的地位于不同的卷

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = 源和目的地指的是同一文件

journal.cli.describe.pipeline.publish.source.has.no.normal.name = 源没有普通名称

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = 发布前源身份已改变

journal.cli.describe.pipeline.publish.source.identity.is.negative = 源身份标识为负

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = 发布前源名称已改变

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = 发布前源名称缺失

journal.cli.describe.pipeline.publish.sync = 描述发布的父目录同步失败：{ $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = 描述帧 { $frame } 没有以相同时间戳再次出现

journal.cli.describe.pipeline.record.parent.changed = 屏幕文字的父目录已改变

journal.cli.describe.pipeline.record.parent.plain = 屏幕文字文件的父目录不是普通目录

journal.cli.describe.pipeline.reopen = 描述处理无法重新打开视频来提取帧载荷

journal.cli.describe.pipeline.resize = 调整分类帧大小失败

journal.cli.describe.pipeline.response.id = 会话响应省略了 id

journal.cli.describe.pipeline.response.unmatched = 未关联的响应

journal.cli.describe.pipeline.retry.binding = { $ocr } 重试帧绑定已改变

journal.cli.describe.pipeline.retry.evidence.missing = 缺少重试证据

journal.cli.describe.pipeline.retry.handler = 原生失败处理程序已改变

journal.cli.describe.pipeline.retry.id = 原生重试身份不是 { $encoding }

journal.cli.describe.pipeline.retry.incomplete = { $ocr } 重试没有到达最后一个合格帧

journal.cli.describe.pipeline.retry.input.changed = 读取期间重试输入已改变

journal.cli.describe.pipeline.retry.input.regular = 重试输入不是普通文件

journal.cli.describe.pipeline.retry.io.allocate = 无法分配暂存区

journal.cli.describe.pipeline.retry.io.dest.namespace = 发布前目的地命名空间已改变

journal.cli.describe.pipeline.retry.io.file.kind = 条目不是普通文件

journal.cli.describe.pipeline.retry.io.file.reparse = 条目是 reparse point

journal.cli.describe.pipeline.retry.io.fsync = { $path } 的父目录 fsync 已降级：{ $error }

journal.cli.describe.pipeline.retry.io.parent.identity = 绑定的父目录身份在发布前已改变

journal.cli.describe.pipeline.retry.io.parent.kind = 父路径不是目录

journal.cli.describe.pipeline.retry.io.parent.rename = 发布前父目录路径名已改变

journal.cli.describe.pipeline.retry.io.parent.reparse = 父目录是 reparse point

journal.cli.describe.pipeline.retry.io.prepare = 准备期间暂存区身份已改变

journal.cli.describe.pipeline.retry.io.stage.identity = 发布前暂存区身份已改变

journal.cli.describe.pipeline.retry.io.stage.namespace = 发布前暂存区命名空间已改变

journal.cli.describe.pipeline.retry.io.tmp = 无法分配唯一临时文件

journal.cli.describe.pipeline.retry.journal = 原生重试 journal 不匹配

journal.cli.describe.pipeline.retry.open = 无法为 { $ocr } 重试重新打开视频

journal.cli.describe.pipeline.retry.permission.changed = 原生重试权限已改变

journal.cli.describe.pipeline.retry.permission.missing = 原生重试权限缺失

journal.cli.describe.pipeline.root.canonicalize.journal.root = 规范化 journal 根目录：{ $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = 无法验证 { $cloud_files } 同步根的状态

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = 文件系统不是 { $ntfs } 或 { $refs }

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = 无法验证文件系统类型

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = journal 根目录包含 reparse point

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = journal 根目录的内部含有 { $nul }

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = journal 根目录的可移植名称无效

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = journal 根目录是 { $cloud_files } 同步根

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = journal 根目录是 reparse point

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = journal 根目录位于非本机卷

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = journal 根目录位于 { $ram } 磁盘

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = journal 根目录位于可移动介质或光盘

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = journal 根目录的路径写法必须规范

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = journal 根目录必须使用完全限定的驱动器路径

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = journal 根目录的卷类型未知

journal.cli.describe.pipeline.root.open.filesystem.root = 打开文件系统根目录：{ $detail }

journal.cli.describe.pipeline.root.open.journal.directory = 打开 journal 目录：{ $detail }

journal.cli.describe.pipeline.root.open.journal.root = 打开 journal 根目录：{ $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = 打开 journal 根目录的上级目录：{ $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = 打开 journal 根目录的命名空间观察句柄失败：{ $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = 打开已验证的驱动器根目录：{ $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = 打开已验证的 journal 根目录：{ $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = 查询 journal 根目录的上级目录的属性：{ $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = 查询 journal 根目录属性：{ $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = 查询 journal 根目录的驱动器类型：{ $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = 查询 journal 根目录身份：{ $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = 查询 journal 根目录的命名空间观察句柄属性失败：{ $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = 查询 journal 根目录的命名空间观察句柄文件标识失败：{ $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = 查询已持有的 journal 根目录属性：{ $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = 查询已持有的 journal 根目录身份：{ $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = 查询已验证的驱动器根目录属性：{ $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = 查询已验证的驱动器根目录身份：{ $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = 查询已验证的 journal 根目录属性：{ $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = 查询已验证的 journal 根目录身份：{ $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = 读取源文件身份：{ $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = 重新获取已打开的 journal 根目录的文件状态失败：{ $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = 获取已打开的 journal 根目录的文件状态失败：{ $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = 获取规范根路径组件的文件状态失败：{ $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = 获取已打开的规范根路径组件的文件状态失败：{ $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = 获取已打开的文件系统根目录的文件状态失败：{ $detail }

journal.cli.describe.pipeline.row.frame = 描述行省略了 { $frame_key }

journal.cli.describe.pipeline.source.bytes = { $ocr } 源字节已改变

journal.cli.describe.pipeline.source.changed = 发布前 { $ocr } 源已改变

journal.cli.describe.pipeline.source.identity = { $ocr } 源身份已改变

journal.cli.describe.pipeline.source.open = 打开期间 { $ocr } 源已改变

journal.cli.describe.pipeline.source.plain = { $ocr } 源文件不是普通文件

journal.cli.describe.pipeline.temp = 无法分配描述的临时文件

journal.cli.describe.pipeline.timestamp = 描述帧 { $frame } 省略了时间戳

journal.cli.describe.pipeline.windows.cleanup = { $detail }；无法移除暂存区 { $stage }：{ $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = 名称包含冒号

journal.cli.describe.pipeline.windows.name.control = 名称包含控制字符

journal.cli.describe.pipeline.windows.name.dot.component = '.' 和 '..' 不是合法名称

journal.cli.describe.pipeline.windows.name.empty = 名称为空

journal.cli.describe.pipeline.windows.name.forbidden.character = 名称包含 { $windows } 不允许的字符

journal.cli.describe.pipeline.windows.name.reserved.device = 该名称由 { $windows } 保留

journal.cli.describe.pipeline.windows.name.root.or.prefix = 名称必须是单个相对路径组件

journal.cli.describe.pipeline.windows.name.separator = 名称包含路径分隔符

journal.cli.describe.pipeline.windows.name.too.long = 名称长于 { $length_limit } 个 { $encoding } 字节

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = 名称以点或空格结尾

journal.cli.describe.pipeline.windows.path.already.exists = 仅创建模式下，发布路径的上级目录 '{ $component }' 意外出现

journal.cli.describe.pipeline.windows.path.classify.install.source = 分类安装源：{ $detail }

journal.cli.describe.pipeline.windows.path.component = 发布路径的组件不可移植：{ $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = 创建发布路径的上级目录：{ $detail }

journal.cli.describe.pipeline.windows.path.dot.component = 发布路径包含 '.' 或 '..'

journal.cli.describe.pipeline.windows.path.drive.relative = 发布路径是驱动器相对路径

journal.cli.describe.pipeline.windows.path.empty = 发布路径为空

journal.cli.describe.pipeline.windows.path.identity.changed = 发布路径身份在已持有的层级 { $level } 已改变

journal.cli.describe.pipeline.windows.path.identity.mismatch = 发布路径的上级目录 '{ $component }' 的身份在创建与重新打开之间已改变

journal.cli.describe.pipeline.windows.path.interior.nul = 发布路径的内部含有 { $nul }

journal.cli.describe.pipeline.windows.path.missing = 发布路径的组件 '{ $component }' 不存在

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = 用于移动文件的发布路径不再指向最终的父目录

journal.cli.describe.pipeline.windows.path.not.directory = 发布路径的上级目录 '{ $component }' 不是目录

journal.cli.describe.pipeline.windows.path.not.regular.file = 发布路径的末级项 '{ $component }' 不是普通文件

journal.cli.describe.pipeline.windows.path.open.install.source = 打开安装源：{ $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = 打开发布路径的上级目录：{ $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = 打开发布路径的锚点：{ $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = 打开用于移动文件的发布路径失败：{ $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = 发布路径超出扩展长度上限

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = 查询安装路径属性：{ $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = 查询安装源身份：{ $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = 查询发布路径的属性：{ $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = 查询发布路径的身份：{ $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = 重新打开发布路径的上级目录：{ $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = 发布路径的上级目录 '{ $component }' 是 reparse point

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = 解析发布路径的当前目录：{ $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = 分类后重新验证安装源：{ $detail }

journal.cli.describe.pipeline.windows.path.root.only = 发布路径是没有目的地的驱动器根目录

journal.cli.describe.pipeline.windows.path.rooted.without.drive = 发布路径有根，但没有驱动器

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = 发布路径带有 { $unc } 或设备前缀

journal.cli.describe.pipeline.windows.path.unstable = 发布路径没有 { $manager } 卷 { $guid }：{ $detail }

journal.cli.describe.pipeline.withdraw = 无法准备屏幕 { $ocr } 的撤回：{ $detail }

journal.cli.describe.settings.finite = { $setting } 必须是有限数

journal.cli.describe.settings.importance = { $setting } 必须是 { $ignore }、{ $low }、{ $normal } 或 { $high }

journal.cli.describe.settings.object = { $setting } 必须是对象

journal.cli.describe.settings.string = { $setting } 必须是字符串

journal.cli.describe.settings.strings = { $setting } 必须是字符串数组

journal.cli.describe.settings.uint = { $setting } 必须是无符号 32 位整数

journal.cli.describe.stored.error.empty = { $category } 的 Markdown 响应为空

journal.cli.describe.stored.error.incomplete = 提取从未完成

journal.cli.describe.stored.error.invalid = { $format } 响应无效

journal.cli.describe.stored.error.invalid.category = { $category } 的 { $format } 响应无效：{ $error }

journal.cli.describe.stored.error.resize = 调整提取帧大小失败

journal.cli.describe.stored.error.schema = { $category } 的模式验证失败

journal.cli.describe.stored.error.schema.detail = { $category } 的模式验证失败：{ $errors }

journal.cli.describe.stored.error.truncated = { $category } 的 Markdown 响应已截断

journal.cli.describe.stored.note.bounded = [{ $mark }：提取输出在写入 journal 前受长度限制；异常长度已修正或截断]

journal.cli.describe.stored.note.ocr = 从你的屏幕识别出的文字，可能包含识别错误。这说明当时可见的内容，不是你读过、输入过或做过的事。遮盖密码和其他机密只是尽力而为；你在屏幕描述中排除的内容不会从这些文字中移除。

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: error: 未知参数：{ $argument }

journal.cli.describe.usage.backfill.arguments = usage: { $syntax }{ $line_break }{ $command }: error: 人脸回填需要 { $arguments }

journal.cli.describe.usage.backfill.budget = usage: { $syntax }{ $line_break }{ $command }: error: 人脸回填限额不在允许范围内

journal.cli.describe.usage.backfill.desktop = usage: { $syntax }{ $line_break }{ $command }: error: 人脸回填只可用于桌面 journal

journal.cli.describe.usage.describe.repeated = usage: { $syntax }{ $line_break }{ $command }: error: { $describe_flag } 提供了不止一次

journal.cli.describe.usage.file.extra = usage: { $syntax }{ $line_break }{ $command }: error: 只能提供一个视频路径

journal.cli.describe.usage.file.required = usage: { $syntax }{ $line_break }{ $command }: error: 缺少必填参数：{ $file }

journal.cli.describe.usage.frames.repeated = usage: { $syntax }{ $line_break }{ $command }: error: { $frames_only_flag } 提供了不止一次

journal.cli.describe.usage.help = usage: { $syntax }

journal.cli.describe.usage.help.extra = usage: { $syntax }{ $line_break }{ $command }: error: { $help_flag } 不接受其他参数

journal.cli.describe.usage.jobs.positive = usage: { $syntax }{ $line_break }{ $command }: error: { $jobs_flag } 需要一个正整数

journal.cli.describe.usage.jobs.repeated = usage: { $syntax }{ $line_break }{ $command }: error: { $jobs_flag } 提供了不止一次

journal.cli.describe.usage.journal.path = usage: { $syntax }{ $line_break }{ $command }: error: { $journal_flag } 需要一个路径

journal.cli.describe.usage.journal.repeated = usage: { $syntax }{ $line_break }{ $command }: error: { $journal_flag } 提供了不止一次

journal.cli.describe.usage.mode.required = usage: { $syntax }{ $line_break }{ $command }: error: 必须恰好提供 { $frames_only_flag } 或 { $describe_flag } 中的一个

journal.cli.describe.usage.redo.mode = usage: { $syntax }{ $line_break }{ $command }: error: { $redo_flag } 需要 { $describe_flag }

journal.cli.describe.usage.redo.repeated = usage: { $syntax }{ $line_break }{ $command }: error: { $redo_flag } 提供了不止一次

journal.cli.describe.usage.registry.extra = usage: { $syntax }{ $line_break }{ $command }: error: { $category_registry_flag } 不接受其他参数

journal.cli.describe.usage.version.extra = usage: { $syntax }{ $line_break }{ $command }: error: { $version_flag } 不接受其他参数

journal.cli.grab.alternatives.days = 可用日期（最近的 5 个）：

journal.cli.grab.alternatives.screens = { $day }/{ $stream }/{ $segment } 中的可用屏幕：

journal.cli.grab.alternatives.segments = { $day }/{ $stream } 中的可用段：

journal.cli.grab.alternatives.streams = { $day } 中的可用流：

journal.cli.grab.error.captured.not.analyzed = { $segment } 中的屏幕 { $screen } 有视频，但没有分析

journal.cli.grab.error.day.not.found = 找不到 { $day } 这一天

journal.cli.grab.error.decode.failed.ids = 解码帧 id 失败：{ $ids }

journal.cli.grab.error.decode.invalid.rgb = 解码视频失败：RGB 帧无效

journal.cli.grab.error.decode.no.video = 解码视频失败：没有视频流

journal.cli.grab.error.decode.video = 解码视频失败：{ $error }

journal.cli.grab.error.decoder.init = 初始化视频解码器失败：{ $error }

journal.cli.grab.error.force.requires.out = { $force_flag } 需要 { $out_flag }

journal.cli.grab.error.frame.id.positive = 帧 id 必须是正整数：得到 '{ $token }'

journal.cli.grab.error.frame.id.unique = 帧 id 必须唯一：{ $frame_id }

journal.cli.grab.error.frame.not.found = 在 { $segment } 的 { $screen } 中找不到帧 id { $frame_id }

journal.cli.grab.error.invalid.frame.id = 帧 id 无效

journal.cli.grab.error.invalid.level4 = 第 4 级载荷无效

journal.cli.grab.error.invalid.level5a = 第 5a 级载荷无效

journal.cli.grab.error.invalid.render.payload = 渲染载荷无效

journal.cli.grab.error.invalid.segment.key = 段 { $segment } 不是合法的 { $format } 键

journal.cli.grab.error.io = 访问 { $path } 失败：{ $error }

journal.cli.grab.error.legacy.schema = 屏幕文件使用没有 frame_id 的旧版模式，无法按帧选择

journal.cli.grab.error.multiple.ids.require.out = 多个帧 id 需要 { $out_flag }

journal.cli.grab.error.out.exists = 输出路径已存在（使用 { $force_flag }）：{ $paths }

journal.cli.grab.error.out.extension = { $out_flag } 必须以 { $extensions } 结尾

journal.cli.grab.error.out.filename = 输出路径没有合法文件名

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } 需要天、流、段、屏幕和帧 id

journal.cli.grab.error.save.image = 保存图像失败：{ $error }

journal.cli.grab.error.screen.not.found = 在 { $day }/{ $stream }/{ $segment } 中找不到屏幕 { $screen }

journal.cli.grab.error.segment.not.found = 在 { $day }/{ $stream } 中找不到段 { $segment }
journal.cli.grab.error.segment.two.folders = 段 { $segment } 在 { $day } 中有两个文件夹，并且都有屏幕。grab 无法判断你要哪一个，请直接打开其中一个：

journal.cli.grab.error.stream.not.found = 在 { $day } 中找不到流 { $stream }

journal.cli.grab.error.timestamp.finite = 时间戳必须是有限数

journal.cli.grab.error.timestamp.invalid = 时间戳无效

journal.cli.grab.error.timestamp.range = 时间戳超出范围

journal.cli.grab.error.too.many.tokens = grab 最多接受 5 个位置标记：天、流、段、屏幕、帧 id

journal.cli.grab.error.unsupported.level = 不支持的输出级别

journal.cli.grab.error.unsupported.level.named = 不支持的输出级别：{ $level }

journal.cli.grab.error.video.missing = 在 { $segment } 里找不到屏幕 { $screen } 的原始视频

journal.cli.grab.error.video.missing.with.reason = { $reason }；仍可运行以下命令查看元数据：{ $command }

journal.cli.grab.frame.note.error = 错误：{ $text }

journal.cli.grab.header.abs.time = abs_time

journal.cli.grab.header.connector = 接口

journal.cli.grab.header.day = 日期

journal.cli.grab.header.end = 结束

journal.cli.grab.header.frame.id = frame_id

journal.cli.grab.header.frames.analyzed = frames_analyzed

journal.cli.grab.header.notes = 备注

journal.cli.grab.header.position = 位置

journal.cli.grab.header.primary = 主要分析

journal.cli.grab.header.screen = 屏幕

journal.cli.grab.header.screens = 屏幕数

journal.cli.grab.header.segment = 段

journal.cli.grab.header.segments = 段数

journal.cli.grab.header.start = 开始

journal.cli.grab.header.status = 状态

journal.cli.grab.header.stream = 流

journal.cli.grab.header.streams = 数据流数

journal.cli.grab.header.timestamp = 时间戳

journal.cli.grab.level4.empty = 此屏幕的分析里没有合格帧。

journal.cli.grab.level4.footer = 检查：      { $inspect_command }{ $line_break }保存一帧：  { $save_one_command }{ $line_break }保存多帧：  { $save_many_command }{ $line_break }{ $line_break }提取方式：{ $line_break }  保存帧时，grab 会从视频开头解码到你请求的最高 frame_id。{ $line_break }  一次保存 7,12,23 与只保存 23 解码的帧数相同。{ $line_break }  一起请求同一屏幕的帧。{ $line_break }  即使保存多帧，也为 PATH 使用图片文件名。

journal.cli.grab.level4.legacy = 已分析 0 帧：文件使用没有 frame_id 的旧版模式

journal.cli.grab.level4.missing.video = 保存模式不可用：{ $reason }。{ $line_break }前面的帧元数据仍可读取。{ $line_break }{ $line_break }检查：{ $command }

journal.cli.grab.level5a.footer = 保存：{ $save_command }{ $line_break }批量：{ $batch_command }

journal.cli.grab.level5a.frame = 帧：{ $value }

journal.cli.grab.level5a.jsonl = JSONL：{ $value }

journal.cli.grab.level5a.notes = 备注：{ $value }

journal.cli.grab.level5a.screen = 屏幕：{ $value }

journal.cli.grab.level5a.time = 时间：{ $value }

journal.cli.grab.level5a.video = 视频：{ $value }

journal.cli.grab.missing.reason.offload = 备份复制原始视频后，你删除了它

journal.cli.grab.missing.reason.owner = 你删除了原始视频

journal.cli.grab.missing.reason.policy = 保留设置标记原始视频后，你删除了它

journal.cli.grab.missing.reason.trash = 原始视频在回收站里，可以在设置里恢复

journal.cli.grab.missing.reason.unknown = 原始视频已经不在你的 journal 里

journal.cli.grab.next = 下一步：{ $command }

journal.cli.grab.saved = 已保存 { $path }

journal.cli.grab.status.analyzed = 已分析

journal.cli.grab.status.captured = 视频已保存，无可用分析

journal.cli.grab.status.missing.offload = 已分析；备份复制原始视频后，你删除了它

journal.cli.grab.status.missing.owner = 已分析；你删除了原始视频

journal.cli.grab.status.missing.policy = 已分析；保留设置标记原始视频后，你删除了它

journal.cli.grab.status.missing.trash = 已分析；原始视频在回收站里

journal.cli.grab.status.missing.unknown = 已分析；原始视频已经不在你的 journal 里

journal.cli.maintenance.backup.erase = 备份抹掉：{ $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = 备份抹掉：错误 { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = 备份抹掉：{ $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = 备份：错误 { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = 备份：错误 { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = 备份：正常 { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = 备份：已跳过。备份已暂停，因此什么都没有运行。运行 `{ $resume }` 即可重新开始。

journal.cli.maintenance.backup.prune.error = 备份清理：错误 { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = 备份清理：错误 { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = 备份清理：正常

journal.cli.maintenance.backup.prune.paused = 备份清理：已跳过。备份已暂停，因此什么都没有运行。运行 `{ $resume }` 即可重新开始。

journal.cli.maintenance.backup.prune.skipped = 备份清理：已跳过

journal.cli.maintenance.backup.skipped = 备份：已跳过


journal.cli.maintenance.backup.unavailable = 备份维护服务不可用。

journal.cli.maintenance.backup.usage.offload = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: error: 无法识别的参数：{ $args }

journal.cli.maintenance.backup.usage.routine = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: error: 无法识别的参数：{ $args }

journal.cli.maintenance.backup.verify.error = 备份校验：错误 { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = 备份校验：错误 { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = 备份校验：正常 { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = 备份校验：已跳过。备份已暂停，因此什么都没有运行。运行 `{ $resume }` 即可重新开始。

journal.cli.maintenance.backup.verify.skipped = 备份校验：已跳过

journal.cli.maintenance.description.backup.erase = 也从备份中移除你选择一并抹掉的内容。

journal.cli.maintenance.description.backup.offload = 备份完成后，将已验证的原始媒体移出本机。

journal.cli.maintenance.description.backup.prune = 应用加密备份保留策略。

journal.cli.maintenance.description.backup.run = 运行加密备份。

journal.cli.maintenance.description.backup.verify = 读回加密备份并进行验证。

journal.cli.maintenance.description.faces.backfill = 根据会议刷新头像建议，包括过去的会议。

journal.cli.maintenance.description.health.mark.raw = 给出待移除的原始媒体。

journal.cli.maintenance.description.health.prune.logs = 清理旧的运行日志。

journal.cli.maintenance.description.retention.owner.voice.originals = 完成删除近期录音的原始音频，这些录音在处理时开启了“排除其他声音”。

journal.cli.maintenance.description.speakers.backfill.labels = 不用模型，为还没有说话人标签的音频标出说话人的姓名。

journal.cli.maintenance.description.speakers.backfill.pool = 根据已经转写的音频补齐声音列表，然后寻找你的声音。

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = 将可能来自同一个人的声音两两配对，供“建议”视图显示。

journal.cli.maintenance.description.speakers.consolidate.pool = 合并听起来像同一个人的未命名声音。

journal.cli.maintenance.description.speakers.discover.voices = 刷新常见声音的发现缓存。

journal.cli.maintenance.description.speakers.name.variants = 为“建议”查找说话人姓名的不同写法。

journal.cli.maintenance.description.trash.erase = 完成因停止而中断的回收站操作，并抹掉已达到等待期限的内容。

journal.cli.maintenance.face.generation = 人脸回填代次未通过准入检查

journal.cli.maintenance.face.log.cache = 人脸回填扫描缓存未保存：{ $detail }

journal.cli.maintenance.face.log.deferred = 人脸参与情况的恢复已延后：{ $detail }

journal.cli.maintenance.face.log.failed = 人脸回填失败：{ $detail }

journal.cli.maintenance.face.priority = 人脸历史优先级不可用：{ $error }

journal.cli.maintenance.face.reconciliation = 人脸核对：{ $error }

journal.cli.maintenance.health.config.days = { $field } 必须是正整数

journal.cli.maintenance.health.config.enabled = { $field } 必须是布尔值

journal.cli.maintenance.health.keep = { $routine }: 你的保留设置会保留全部原始媒体。

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: 有些项无法列出：

journal.cli.maintenance.health.mark.summary = { $routine }：新增项：{ $new }。{ $line_break }  当前总计：{ $total }。

journal.cli.maintenance.health.mark.unavailable = { $routine }: 无法生成列表：{ $error }

journal.cli.maintenance.health.prune.args.integer = usage: { $command } { $syntax }{ $line_break }{ $command }: error: argument { $flag }: 无效的整数值：'{ $value }'

journal.cli.maintenance.health.prune.args.missing = usage: { $command } { $syntax }{ $line_break }{ $command }: error: argument { $flag }: 需要一个参数

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag } 必须是正整数

journal.cli.maintenance.health.prune.args.unexpected = usage: { $command } { $syntax }{ $line_break }{ $command }: error: 无法识别的参数：{ $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $indent }{ $class }: { $files } 个文件，{ $dirs } 个缓存目录，{ $bytes }
    }
    }

journal.cli.maintenance.health.prune.disabled = { $routine }：已停用

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = journal 目录不可用

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
       *[other] { $dirs_quantity ->
           *[other] { $routine }：将清理 { $files } 个运行日志文件、{ $dirs } 个缓存目录，{ $bytes } { $cutoff_field }{ $cutoff }
        }
    }

journal.cli.maintenance.health.prune.queue = 有一条日志已移除，但其搜索更新无法入队：{ $error }

journal.cli.maintenance.health.prune.refused = { $routine }: 部分日志无法清理：{ $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: 部分日志无法清理：保留工具拒绝了，且没有指出是哪一条。

journal.cli.maintenance.health.prune.result = { $files_quantity ->
       *[other] { $dirs_quantity ->
           *[other] { $routine }：已清理 { $files } 个运行日志文件、{ $dirs } 个缓存目录，{ $bytes } { $cutoff_field }{ $cutoff }
        }
    }

journal.cli.maintenance.health.prune.unavailable = { $routine }: 无法清理日志：{ $error }

journal.cli.maintenance.health.prune.undateable = { $indent }错误：无法判断该条目的保留日期

journal.cli.maintenance.health.prune.unreadable = { $indent }错误：{ $detail }

journal.cli.maintenance.health.unavailable = journal 的维护服务不可用。

journal.cli.maintenance.health.usage = usage: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: error: 无法识别的参数：{ $args }

journal.cli.maintenance.help.list = usage: { $syntax }

journal.cli.maintenance.help.root = usage: { $syntax }

journal.cli.maintenance.help.run = usage: { $syntax }

journal.cli.maintenance.help.sync = usage: { $syntax }

journal.cli.maintenance.list.empty = 未找到维护例程。

journal.cli.maintenance.list.heading.description = 说明

journal.cli.maintenance.list.heading.every = 间隔

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = 运行时限

journal.cli.maintenance.list.heading.status = 状态

journal.cli.maintenance.list.status.divergent = 已偏离

journal.cli.maintenance.list.status.missing = 缺失

journal.cli.maintenance.list.status.nothere = 不在

journal.cli.maintenance.list.status.synced = 已同步

journal.cli.maintenance.missing.root = usage: { $syntax }{ $line_break }{ $command }: error: 缺少必填参数：{ $argument }

journal.cli.maintenance.missing.run = usage: { $syntax }{ $line_break }{ $command }: error: 缺少必填参数：{ $argument }

journal.cli.maintenance.retention.import.owed = 导入音频清理未完成：{ $error }

journal.cli.maintenance.retention.owed = 拥有者声音原始音频清理未完成：{ $error }

journal.cli.maintenance.retention.summary = { $routine }: 已删除 { $deleted }，已删除但无记录 { $deleted_unrecorded }，已不存在 { $gone }，仍待清理 { $owed }，永久保留 { $refused }，无法证实 { $not_provable }，无需清理 { $not_owed }，因正忙而跳过 { $skipped }，事件无法读取 { $unknown }

journal.cli.maintenance.retention.usage = usage: { $id } 不接受参数。

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
   *[other] 维护例程 { $id } 尚未实现（转发了 { $count } 个参数）。
    }

journal.cli.maintenance.routine.unknown = 未知维护例程：{ $id }。运行 `{ $command }` 查看可用例程。

journal.cli.maintenance.schedule.error = 读取或更新 { $path } 出错：{ $error }

journal.cli.maintenance.schedule.io = 时间表 I/O 失败：{ $detail }

journal.cli.maintenance.schedule.malformed = { $path } 的时间表配置格式错误

journal.cli.maintenance.schedule.metadata = 未知的时间表元数据键：{ $keys }

journal.cli.maintenance.schedule.shape = { $path }：时间表配置必须是 JSON 对象

journal.cli.maintenance.schedule.state.shape = { $path } 处的时间表状态必须是 JSON 对象

journal.cli.maintenance.speakers.discovery.helper = 说话人发现辅助程序在 { $stage } 阶段失败：{ $reason }

journal.cli.maintenance.speakers.discovery.input = 说话人发现失败：{ $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = 拥有者声音查找失败：{ $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = 说话人候选合并失败：{ $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = 刷新说话人候选对失败：{ $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = 说话人标签回填失败：{ $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = 说话人姓名变体刷新失败：{ $error }

journal.cli.maintenance.speakers.not.admitted = 说话人发现代次未通过维护入口的准入检查

journal.cli.maintenance.speakers.usage.backfill.labels = usage: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = usage: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = usage: { $command }

journal.cli.maintenance.speakers.usage.name.variants = usage: { $command }

journal.cli.maintenance.sync.added = 已添加：{ $count }：{ $ids }

journal.cli.maintenance.sync.added.empty = 已添加：0

journal.cli.maintenance.sync.disabled = 已停用：{ $count }：{ $ids }

journal.cli.maintenance.sync.disabled.empty = 已停用：0

journal.cli.maintenance.sync.divergent = 已偏离：{ $count }：{ $ids }

journal.cli.maintenance.sync.divergent.empty = 已偏离：0

journal.cli.maintenance.sync.removed = 已移除：{ $count }：{ $ids }

journal.cli.maintenance.sync.removed.empty = 已移除：0

journal.cli.maintenance.sync.synced = 已同步：{ $count }：{ $ids }

journal.cli.maintenance.sync.synced.empty = 已同步：0

journal.cli.maintenance.sync.warning.disabled = 警告：{ $id } 时间表已停用；已保持停用

journal.cli.maintenance.sync.warning.divergent = 警告：{ $id } 时间表已偏离；已保持原样

journal.cli.maintenance.trash.erased = 回收站：已抹掉 { $erased }，已完成 { $finished }，等待中 { $waiting }，失败 { $failed }

journal.cli.maintenance.trash.error = 回收站：{ $failure }

journal.cli.maintenance.trash.usage = usage: { $id } 不接受参数。

journal.cli.maintenance.usage.face = usage: { $syntax }{ $line_break }{ $command }: error: 无法识别的参数：意外的人脸核对参数

journal.cli.maintenance.usage.unknown = usage: { $syntax }{ $line_break }{ $command }: error: 无法识别的参数：{ $arguments }

journal.cli.offload.guidance.changed.retry = 移出本机已停止，因为运行期间你的 journal 有变化。没有从这台电脑移除任何内容。再运行一次。

journal.cli.offload.guidance.changed.review = 移出本机已停止，因为运行期间你的 journal 发生了变化。没有从这台电脑移除任何内容。针对此问题获取帮助。

journal.cli.offload.guidance.clock = 无法确认操作时钟。

journal.cli.offload.guidance.journal = 无法确认你的 journal 文件夹，因此移出本机已停止。再次运行；如果再次停止，获取帮助。

journal.cli.offload.guidance.platform = 此平台不能执行移出本机。

journal.cli.offload.guidance.start = 移出本机没有开始。

journal.cli.offload.guidance.tool = 使用已安装的 { $solstone } 命令及其附带的备份工具。

journal.cli.offload.guidance.unfinished = 移出本机在完成前停止了。在备份中的副本完成检查前，它不会移除原始文件。再次运行；如果再次停止，获取帮助。

journal.cli.offload.stopped.archive.activity.busy = 移出本机已停止：已有另一项备份或恢复操作正在运行。

journal.cli.offload.stopped.archive.activity.unavailable = 移出本机已停止：无法准备备份或恢复工作。

journal.cli.offload.stopped.archive.cancelled = 移出本机已停止：归档操作已取消。

journal.cli.offload.stopped.archive.clock.changed = 移出本机已停止：归档时钟倒退了。

journal.cli.offload.stopped.archive.configuration.changed = 移出本机已停止：归档配置变了。

journal.cli.offload.stopped.archive.configuration.unavailable = 移出本机已停止：无法读取归档配置。

journal.cli.offload.stopped.archive.credentials.expired = 移出本机已停止：归档凭据已过期。

journal.cli.offload.stopped.archive.deadline.exceeded = 移出本机已停止：归档操作已到截止时间。

journal.cli.offload.stopped.archive.invalid.credential.expiry = 移出本机已停止：归档凭据的到期时间无效。

journal.cli.offload.stopped.archive.invalid.selection = 移出本机操作已停止：归档来源必须是至少一个绝对路径。

journal.cli.offload.stopped.archive.journal.identity.changed = 移出本机已停止：无法确认你的 journal。

journal.cli.offload.stopped.archive.not.configured = 移出本机已停止：归档备份未配置。

journal.cli.offload.stopped.archive.repository.identity.changed = 移出本机已停止：备份不再匹配。

journal.cli.offload.stopped.archive.repository.identity.invalid = 移出本机已停止：无法识别该备份。

journal.cli.offload.stopped.archive.snapshot.identity.invalid = 移出本机已停止：归档没有返回完整的快照标识。

journal.cli.offload.stopped.archive.source.unavailable = 移出本机已停止：无法确认准备好的归档文件。

journal.cli.offload.stopped.archive.tool.unavailable = 移出本机已停止：归档工具不可用。

journal.cli.offload.stopped.archive.unresolved.activity = 移出本机已停止：你的 journal 还有未完成的备份或恢复工作。

journal.cli.offload.stopped.creation = 移出本机已停止：生成方案没有完成。

journal.cli.offload.stopped.inputs.io = 移出本机已停止：你的 journal 里有一个文件无法打开或读取。

journal.cli.offload.stopped.inputs.space = 移出本机操作已停止：这台电脑的可用空间不足（可用 { $available }，需要 { $required }）。

journal.cli.offload.stopped.native.start = 移出本机已停止：归档启动被拒绝（状态 { $status }）。

journal.cli.offload.stopped.plan.incomplete = 移出本机已停止：准备方案没有完成。

journal.cli.offload.stopped.planning = 移出本机已停止：移出本机无法准备它的方案。

journal.cli.offload.stopped.readback = 移出本机已停止：从你的备份回读副本失败。

journal.cli.offload.stopped.readback.credentials.unavailable = 移出本机已停止：归档读取凭据不可用。

journal.cli.offload.stopped.readback.incomplete.discovery = 移出本机已停止：归档遍历没有计入每一个节点。

journal.cli.offload.stopped.readback.invalid.selection = 移出本机已停止：选中的归档文件无效。

journal.cli.offload.stopped.readback.native.failure = 移出本机已停止：无法准备已归档文件。

journal.cli.offload.stopped.readback.not.configured = 移出本机已停止：读取已归档文件尚未配置。

journal.cli.offload.stopped.readback.snapshot.node.unavailable = 移出本机已停止：无法确认已归档文件。

journal.cli.offload.stopped.readback.target.root.changed = 移出本机已停止：无法在你的 journal 里准备该文件。

journal.cli.offload.stopped.readback.tool.changed = 移出本机已停止：已安装的归档工具变了；重试。

journal.cli.offload.stopped.readback.tool.failed = 移出本机已停止：归档读取命令失败。

journal.cli.offload.stopped.readback.tool.unavailable = 移出本机已停止：已安装的归档工具不可用。

journal.cli.offload.stopped.readback.unsupported = 移出本机已停止：此平台不能读取已归档文件。

journal.cli.offload.stopped.readback.unsupported.backend = 移出本机已停止：此备份目的地不能读取已归档文件。

journal.cli.offload.stopped.readback.unsupported.tool.version = 移出本机已停止：已安装的归档工具版本不受支持。

journal.cli.offload.stopped.record = 移出本机已停止：保存移出本机的记录失败。

journal.cli.offload.stopped.selection = 移出本机已停止：无法确认选中的录音。

journal.cli.offload.stopped.temporary.copy = 移出本机已停止：制作临时副本失败。

journal.cli.offload.stopped.unfinished.work = 移出本机已停止：你的 journal 还有未完成的工作。

journal.cli.reprocess.empty.range = 从 { $day } 到 { $through } 没有数据

journal.cli.reprocess.facet.classification = { $path }：分面分类无效

journal.cli.reprocess.facet.utf8 = 非 { $encoding } 分面

journal.cli.reprocess.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }提交过去的 journal 日以重新处理{ $line_break }{ $line_break }位置参数：{ $line_break }{ $day_column }过去的一天，用 { $date_format } 格式{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }显示此帮助并退出{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }包含终点，用 { $date_format } 格式{ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }请求重试一个失败的每日处理步骤{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }该单元的分面；单元有分面时必填{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }强制完整的每日重跑，并保留标记（不会{ $line_break }                     把该天标为已更新）{ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }把该天标为有新的原始数据，以便每日处理{ $line_break }                     重新入队，再推动一次排空{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }给出该天或范围内欠下的每日产出及原因，{ $line_break }                     但不提交任何内容{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }配合 { $owed_flag }，把每一天报告为状态和计数：其{ $line_break }                     标记、覆盖、已有多少每日产出，以及{ $line_break }                     按原因仍欠多少{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }启用详细输出{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }启用调试日志

journal.cli.reprocess.input.day = { $day } 这一天无效

journal.cli.reprocess.intent.busy = 所请求的这一天正由另一个执行器占用

journal.cli.reprocess.intent.invalid.day = 无效的处理日

journal.cli.reprocess.intent.uncertain = 无法确认处理请求是否已写入：{ $outcome }

journal.cli.reprocess.intent.unrecognized = 无法识别的处理请求

journal.cli.reprocess.native.arguments = 原生 { $binary } { $verb } 失败：参数不是有效的 { $encoding }

journal.cli.reprocess.no.data = 没有 { $day } 这一天的数据

journal.cli.reprocess.no.engine = 还没有选择模型。在思考页选一个，然后重试

journal.cli.reprocess.owed.internal = { $flag } 只报告；使用 { $function }

journal.cli.reprocess.owed.only = { $owed_flag } 只报告；没有提交任何内容

journal.cli.reprocess.owed.summary = { $owed_quantity ->
       *[other] { $days_quantity ->
           *[other] { $unreadable_quantity ->
               *[other] { $days } 个过去的日期上有 { $owed } 项仍欠产出；{ $unreadable } 天无法读取
            }
        }
    }

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
       *[other] { $days_quantity ->
           *[other] { $unreadable_quantity ->
               *[other] { $days } 个过去的日期上有 { $owed } 项仍欠产出：{ $summary }；{ $unreadable } 天无法读取
            }
        }
    }

journal.cli.reprocess.past.only = 重新处理只针对过去（不能重新处理今天或未来的一天）

journal.cli.reprocess.path.utf8 = 非 { $encoding } 来源路径

journal.cli.reprocess.range.plan = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] 从头重新处理计划：{ $break }有数据的 { $days } 天（{ $segments } 段）将入队。进度可在 { $top } 或 { $health } 查看。请求在监督进程重启后仍保留；无法从头完成的一天会按普通重新处理完成。{ $break }这些天可能要数小时；各项任务之间优先今天的工作。{ $break }附带 { $yes } 重新运行以继续
    }
    }

journal.cli.reprocess.range.saved = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] 已保存从头重新处理 { $days } 天（{ $segments } 段）的请求{ $break }可在状态中查看进度；今天的工作优先
    }
    }

journal.cli.reprocess.record.invalid = 每日单元记录格式错误：每日单元标识无效

journal.cli.reprocess.record.io = I/O 错误：{ $cause }

journal.cli.reprocess.record.mismatch = 每日单元记录格式错误：{ $path } 处记录里的标识不一致：期望 { $expected }，发现 { $found }

journal.cli.reprocess.retry.accepted = 此每日产出已被接受

journal.cli.reprocess.retry.disabled = 每日 talent 不再启用

journal.cli.reprocess.retry.invalid.day = 重试日期无效

journal.cli.reprocess.retry.invalid.unit = 重试单元无效

journal.cli.reprocess.retry.missing = 缺少每日单元

journal.cli.reprocess.retry.missing.evidence = 缺少暂留证据

journal.cli.reprocess.retry.no.longer.held = 单元已不再暂留

journal.cli.reprocess.retry.not.daily = 不是每日工作

journal.cli.reprocess.retry.state = 未解决当前状态时，无法重试这个每日单元

journal.cli.reprocess.schedule.lookback = 每日安排的回溯超出 { $range }

journal.cli.reprocess.schema.missing = 缺少模式提示词的路径

journal.cli.reprocess.schema.name = 模式必须是文件名

journal.cli.reprocess.shape.invalid = { $path } 的结构无效

journal.cli.reprocess.shape.object = 结构配套文件不是对象

journal.cli.reprocess.shape.written = 已写入的来源结构无效：{ $path }

journal.cli.reprocess.source.json.object = { $path } 不是 { $encoding } 对象

journal.cli.reprocess.source.line.error = { $path } 第 { $line } 行：{ $error }

journal.cli.reprocess.source.line.object = { $path } 第 { $line } 行不是对象

journal.cli.reprocess.source.symlink = 每日来源是符号链接：{ $path }

journal.cli.reprocess.source.utf8 = 非 { $encoding } 的每日来源路径

journal.cli.reprocess.submitted.from.scratch = 已提交 { $day } 的重新处理（from-scratch）

journal.cli.reprocess.submitted.mark.updated = 已提交 { $day } 的重新处理（mark-updated）

journal.cli.reprocess.submitted.process.now = 已提交 { $day } 的重新处理（process-now）

journal.cli.reprocess.talent.overrides = 读取 { $path } 的 talent 覆盖失败

journal.cli.reprocess.template.utf8 = 非 { $encoding } 的模板名

journal.cli.reprocess.through.order = { $through_flag } 必须是起始日或更晚

journal.cli.reprocess.through.required = { $through_flag } 需要 { $from_scratch_flag }

journal.cli.reprocess.unit.failed = 重新处理单元失败：{ $error }

journal.cli.reprocess.unit.saved = 已为 { $day } 的 { $unit } 保存重试请求

journal.cli.reprocess.unreadable = { $day }  （无法读取：{ $error }）

journal.cli.reprocess.usage.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: error: argument { $option }: 不能与参数 { $previous } 同时使用

journal.cli.reprocess.usage.missing.day = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: error: 缺少必填参数：{ $positional }

journal.cli.reprocess.usage.missing.value = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: error: argument { $option }: 需要一个参数

journal.cli.reprocess.usage.requires = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: error: argument { $option }: 需要 { $required }

journal.cli.reprocess.usage.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: error: 无法识别的参数：{ $arguments }

journal.cli.reprocess.waiting = 请求已保存；用 { $start_command } 启动后台服务来处理它

journal.cli.retention.proposal.eligible = 保留策略判定：符合条件 { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = 保留策略判定：永久保留

journal.cli.retention.proposal.no.anchor = 保留策略判定：缺少锚点 { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = 移除失败，提案尚未记下

journal.cli.retention.proposal.young = 保留策略判定：未达到保留期限 { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = 无法检查你的 journal，所以这次删除已停止

journal.cli.retention.recovery.activity.busy = 你的 journal 正忙于另一项工作

journal.cli.retention.recovery.activity.hold = 另一项 journal 操作需要先处理，这次移除才能继续

journal.cli.retention.recovery.activity.reserved = 这个位置已预留给一项 journal 操作，无法移除

journal.cli.retention.recovery.path.directory = 本应是录制文件的位置是个文件夹

journal.cli.retention.recovery.path.invalid = 这个位置不是你的 journal 里的文件

journal.cli.retention.recovery.path.outside = 这不在你的 journal 里，所以保持原样

journal.cli.retention.recovery.path.permission = 无法读取或移除该文件，通常是权限问题

journal.cli.retention.recovery.path.unavailable = 无法移除该文件；journal 未改动

journal.cli.retention.recovery.record.prepare = 无法准备这次移除的记录

journal.cli.retention.recovery.record.write = 无法写入这次移除的记录

journal.cli.retention.recovery.segment.busy = 另一个进程正在处理这段

journal.cli.retention.recovery.segment.gone = 这段已被移除

journal.cli.retention.recovery.segment.live.occupied = 这段原来的位置写入了新内容，所以这段仍单独保留，未覆盖新内容

journal.cli.retention.recovery.segment.missing = 你的 journal 里没有这段

journal.cli.retention.recovery.segment.staged = 这段正在移除，已单独暂存；移除完成前，不会与其他段一起列出

journal.cli.retention.recovery.segment.unconfirmed = 无法确认它已不在，所以不会报告为已移除

journal.cli.retention.recovery.segment.unfinished = 这段此前的移除没有完成；重试前需要查看

journal.cli.retention.removal.uncertain = 无法完成或确认删除。需要恢复。

journal.cli.schedule.cell.disabled = 已停用

journal.cli.schedule.cell.invalid = 无效

journal.cli.schedule.cell.midnight = 午夜

journal.cli.schedule.cell.never = 从未

journal.cli.schedule.cell.now = 现在

journal.cli.schedule.config = 配置：{ $path }

journal.cli.schedule.empty = 没有已配置的安排。{ $line_break }{ $line_break }把安排添加到：{ $path }

journal.cli.schedule.error.cmd.invalid = 安排“{ $name }”的命令无效

journal.cli.schedule.error.config.malformed = { $path } 的安排配置格式错误

journal.cli.schedule.error.config.not.object = { $path } 的安排配置必须是 JSON 对象

journal.cli.schedule.error.config.unreadable = 无法读取 { $path } 的安排配置

journal.cli.schedule.error.entry.invalid = 安排“{ $name }”不是有效条目

journal.cli.schedule.error.state.malformed = { $path } 的调度器状态格式错误

journal.cli.schedule.error.state.not.object = { $path } 的调度器状态必须是 JSON 对象

journal.cli.schedule.error.state.unreadable = 无法读取 { $path } 的调度器状态

journal.cli.schedule.header.cmd = 命令

journal.cli.schedule.header.every = 间隔

journal.cli.schedule.header.last.run = 上次运行

journal.cli.schedule.header.name = 名称

journal.cli.schedule.header.next.due = 下次运行

journal.cli.schedule.tag.disabled = [已停用]

journal.cli.schedule.weekly.friday = 周五 { $time }

journal.cli.schedule.weekly.monday = 周一 { $time }

journal.cli.schedule.weekly.saturday = 周六 { $time }

journal.cli.schedule.weekly.sunday = 周日 { $time }

journal.cli.schedule.weekly.thursday = 周四 { $time }

journal.cli.schedule.weekly.tuesday = 周二 { $time }

journal.cli.schedule.weekly.wednesday = 周三 { $time }

journal.cli.segment.argument.missing = usage: { $syntax }{ $line_break }{ $command }: error: 缺少必填参数：{ $input }

journal.cli.segment.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: error: 无法识别的参数：{ $arguments }

journal.cli.segment.check.backward = 反向链

journal.cli.segment.check.chain.no.day = 设置了 { $prev_segment_key }，但没有 { $prev_day_key }

journal.cli.segment.check.chain.no.successor = 找不到下一段，也不是流尾

journal.cli.segment.check.chain.previous = 找到了上一段

journal.cli.segment.check.chain.start = 没有上一段

journal.cli.segment.check.chain.tail = 流尾

journal.cli.segment.check.content.empty = 没有 { $audio_file }、{ $screen_file } 或 { $browser_files }

journal.cli.segment.check.content.present = 内容文件存在

journal.cli.segment.check.directory.absent = 缺少段目录

journal.cli.segment.check.directory.exists = 目录存在

journal.cli.segment.check.directory.missing = 缺少目录

journal.cli.segment.check.forward = 正向链

journal.cli.segment.check.index = 索引是否存在

journal.cli.segment.check.index.absent = journal 索引不可用

journal.cli.segment.check.index.error = journal 索引错误：{ $error }（运行：{ $index_command }）

journal.cli.segment.check.index.missing = 段未编入索引

journal.cli.segment.check.index.present = 段已编入索引

journal.cli.segment.check.marker.exists = { $stream_file } 存在

journal.cli.segment.check.marker.invalid = { $stream_file } 的 { $json_format } 无效

journal.cli.segment.check.marker.missing = { $stream_file } 缺失

journal.cli.segment.check.marker.no.stream = { $stream_file } 缺少流字段

journal.cli.segment.check.marker.valid = { $stream_file } 有效

journal.cli.segment.check.next = 下一段 { $path }

journal.cli.segment.check.previous.missing = 缺少上一段 { $path }

journal.cli.segment.day.empty = 未找到 { $day } 的段

journal.cli.segment.guard.activity = 另一项 journal 操作需要先处理，这次更改才能继续

journal.cli.segment.guard.binding = 无法检查 journal，所以这次更改先暂留

journal.cli.segment.guard.reserved = 这个位置已预留给一项 journal 操作，无法更改

journal.cli.segment.help.inspect = usage: { $syntax }{ $break }{ $break }位置参数：{ $break }{ $option_3 }段路径：{ $example_path } (例如{ $break }{ $syntax_line_4 }{ $break }{ $break }选项：{ $break }{ $option_7 }显示此帮助信息并退出{ $break }{ $option_8 }以 { $json_format } 输出

journal.cli.segment.help.list = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }位置参数：{ $break }{ $option_5 }{ $day_format } 格式的日期{ $break }{ $break }选项：{ $break }{ $option_8 }显示此帮助信息并退出{ $break }{ $option_9 }筛选到指定流{ $break }{ $option_10 }以 { $json_format } 输出

journal.cli.segment.help.move = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }位置参数：{ $break }{ $option_6 }段路径：{ $example_path } (例如{ $break }{ $syntax_line_7 }{ $break }{ $break }选项：{ $break }{ $option_10 }显示此帮助信息并退出{ $break }{ $option_11 }目标日期（{ $day_format }）{ $break }{ $option_12 }新时间（{ $time_format }），保留原来的时长{ $break }{ $option_13 }显示计划，不做更改{ $break }{ $option_14 }显示详细进度

journal.cli.segment.help.top = usage: { $syntax }{ $break }{ $break }检查并管理 journal 段{ $break }{ $break }位置参数：{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }列出一天的段{ $break }{ $option_7 }显示段的元数据{ $break }{ $option_8 }校验段的完整性{ $break }{ $option_9 }把段移到另一天或时间{ $break }{ $break }选项：{ $break }{ $option_12 }显示此帮助信息并退出{ $break }{ $option_13 }启用详细输出{ $break }{ $option_14 }启用调试日志

journal.cli.segment.help.verify = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }位置参数：{ $break }{ $option_4 }段路径：{ $example_path }{ $break }{ $break }选项：{ $break }{ $option_7 }显示此帮助信息并退出{ $break }{ $option_8 }校验一天的全部段{ $break }{ $option_9 }以 { $json_format } 输出

journal.cli.segment.identity.default = 无法列出段：名为“{ $default_stream }”的数据流目录无法表示为记录标识：{ $path }

journal.cli.segment.identity.duplicate = 段列表被拒绝：多段共用流 { $stream } 的键 { $key }

journal.cli.segment.identity.encoding = 段列表被拒绝：段路径无法用 { $encoding } 表示：{ $path }

journal.cli.segment.identity.refused = 段列表被拒绝：{ $detail }

journal.cli.segment.inspect.chain = 链：

journal.cli.segment.inspect.events = { $quantity ->
   *[other] 事件：{ $entries } 个
    }

journal.cli.segment.inspect.events.tracts = { $quantity ->
   *[other] 事件：{ $entries } 个（{ $tracts }）
    }

journal.cli.segment.inspect.files = 文件（{ $count }）：

journal.cli.segment.inspect.index.error = 索引：错误（{ $error }）- 运行：{ $index_command }

journal.cli.segment.inspect.index.missing = 索引：未编入索引

journal.cli.segment.inspect.index.unavailable = 索引：不可用

journal.cli.segment.inspect.indexed = { $quantity ->
   *[other] 索引：已编入索引（{ $chunks } 块）
    }

journal.cli.segment.inspect.next = 下一段：{ $next }

journal.cli.segment.inspect.next.none = 下一段：无

journal.cli.segment.inspect.next.tail = 下一段：数据流末尾

journal.cli.segment.inspect.path = 段：{ $path }

journal.cli.segment.inspect.prev = 上一段：{ $previous }

journal.cli.segment.inspect.prev.missing = 上一段：{ $path } [缺失]

journal.cli.segment.inspect.prev.none = 上一段：无

journal.cli.segment.inspect.size = 大小：{ $size }

journal.cli.segment.inspect.stream = 数据流：{ $stream }

journal.cli.segment.inspect.stream.seq = 数据流：{ $stream }（序号 { $sequence }）

journal.cli.segment.inspect.talents = talents（{ $count }）：

journal.cli.segment.inspect.time = 时间：  { $range }（{ $seconds } 秒）

journal.cli.segment.list.heading.dur = 时长

journal.cli.segment.list.heading.files = 文件

journal.cli.segment.list.heading.segment = 段

journal.cli.segment.list.heading.size = 大小

journal.cli.segment.list.heading.stream = 流

journal.cli.segment.list.heading.talents = talents

journal.cli.segment.list.heading.time = 时间

journal.cli.segment.missing = 未找到段：{ $path }

journal.cli.segment.move.day.format = { $to_day_flag } 格式无效：{ $to_day }（应为 { $date_format }）

journal.cli.segment.move.directory.created = 已创建目录：{ $path }

journal.cli.segment.move.directory.exists = 目标 { $destination } 已存在；未做更改

journal.cli.segment.move.directory.failed = 第 1 步移动目录失败：{ $error }；仍以源目录和索引为准

journal.cli.segment.move.directory.moved = 已移动目录：{ $source } -> { $destination }

journal.cli.segment.move.dry = [试运行] 未做更改

journal.cli.segment.move.events.none = 没有 { $event_file } 需要重写

journal.cli.segment.move.events.rewritten = { $quantity ->
   *[other] 已重写 { $count } 行 { $event_file }（日期：{ $source_day }->{ $destination_day }，段：{ $source }->{ $destination }）
    }

journal.cli.segment.move.exists = 段 { $segment } 在 { $day }/{ $stream } 已存在。用 { $to_time_flag } 指定另一个时间。

journal.cli.segment.move.fail.ambiguous = { $quantity ->
   *[other] 第 3 步在移动后后继补丁不一致：链不明确：{ $count } 个后继未打补丁
    }

journal.cli.segment.move.fail.events = 第 2 步在移动后事件重写不一致：{ $detail }

journal.cli.segment.move.fail.health.marker = 第 6 步移动后更新运行状况标记时出现不一致：{ $detail }

journal.cli.segment.move.fail.search = 第 5 步在移动后搜索更新不一致：搜索更新无法加入队列：{ $error }

journal.cli.segment.move.fail.successor = 第 3 步在移动后后继补丁不一致：{ $detail }

journal.cli.segment.move.fail.tail.locked = 第 4 步在移动后流尾修复不一致：无法锁定流记录

journal.cli.segment.move.fail.tail.malformed = 第 4 步在移动后流尾修复不一致：流记录格式错误

journal.cli.segment.move.fail.tail.no.record = 第 4 步移动后修复数据流末尾时出现不一致：没有数据流记录；未重新写入标识

journal.cli.segment.move.fail.tail.write = 第 4 步在移动后流尾修复不一致：原子发布失败

journal.cli.segment.move.markers.touched = 运行状况标记涉及的日期：{ $days }

journal.cli.segment.move.no.duration = 来源段的键没有时长

journal.cli.segment.move.no.marker = 来源段中没有 { $stream_file }

journal.cli.segment.move.no.slot = { $to_day } 的 { $destination_segment } 附近没有可用段槽位

journal.cli.segment.move.plan = 移动：{ $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
   *[other] 待打补丁的后继：（不明确：{ $count } 个）
    }

journal.cli.segment.move.plan.events = { $event_file } 行数：{ $count }

journal.cli.segment.move.plan.index = 索引块：{ $chunks }

journal.cli.segment.move.plan.index.error = 索引读取错误：{ $error }（将尝试删除并重新索引；运行：{ $index_command }）

journal.cli.segment.move.plan.markers = 运行状况标记：{ $source_day }，{ $destination_day }

journal.cli.segment.move.plan.successor = 待打补丁的后继：{ $path }

journal.cli.segment.move.plan.tail = 待打补丁的后继：（无 - 流尾）

journal.cli.segment.move.running = 正在执行移动…

journal.cli.segment.move.same = 来源与目标相同

journal.cli.segment.move.search.queued = 搜索更新已进入队列

journal.cli.segment.move.stream.mismatch = 流不匹配：路径为“{ $path_stream }”，但 { $stream_file } 为“{ $marker_stream }”

journal.cli.segment.move.stream.rebuilt = 已重建流状态：{ $stream }

journal.cli.segment.move.successor.none = 没有要打补丁的后继（流尾）

journal.cli.segment.move.successor.patched = 已修补后继 { $path }

journal.cli.segment.move.talents = { $command } 会对受到更改影响的日期重新运行每日 talent

journal.cli.segment.move.time.format = { $to_time_flag } 格式无效：{ $time }（应为 { $time_format }）

journal.cli.segment.path.syntax = 段路径必须是 { $path_form }（例如 { $example }）

journal.cli.segment.relocation.deleted = 这段已被拥有者删除

journal.cli.segment.relocation.location = 段的位置与计划的移动不符

journal.cli.segment.relocation.marker = 无法读取标记

journal.cli.segment.status.pass = 通过

journal.cli.segment.verify.day.result = { $quantity ->
   *[other] 摘要：{ $passed }/{ $total } 个检查通过
    }

journal.cli.segment.verify.input = { $verb } 需要段路径或 { $day_flag }

journal.cli.segment.verify.result = { $quantity ->
   *[other] { $passed }/{ $total } 个检查通过
    }

journal.cli.share.activities = 无法读取 { $day } 的 { $facet } 活动：{ $detail }

journal.cli.share.activity.missing = { $day } 的 { $facet } 里没有活动“{ $activity }”

journal.cli.share.activity.unmatched = 活动“{ $activity }”与 { $person } 不符

journal.cli.share.facets = 无法列出分面：{ $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = usage: { $syntax }{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }实体 id，或一个人的唯一名称或别名{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }要读取的日期{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }仅此分面（默认：每个分面）

journal.cli.share.help.package = usage: { $syntax }{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }实体 id，或一个人的唯一名称或别名{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }该活动的日期{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }该活动的分面{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }活动 id

journal.cli.share.help.root = usage: { $syntax }{ $line_break }{ $line_break }查找已关联的人参与过的活动，并预览将共享的内容。{ $line_break }两个子命令都只读取 journal。{ $line_break }{ $line_break }命令：{ $line_break }{ $match_command }列出当天与一个人匹配的活动，每条各一行 { $json }{ $line_break }{ $package_command }打印一项匹配活动的限定范围摘要包

journal.cli.share.parse.argument = { $command }: error: 无法识别的参数 '{ $argument }'

journal.cli.share.parse.duplicate = { $command }: error: { $flag } 给出了不止一次

journal.cli.share.parse.encoding = { $command }: error: 参数必须是有效的 { $encoding }

journal.cli.share.parse.missing = { $command }: error: 需要子命令

journal.cli.share.parse.required = { $command }: error: { $option } 是必填项

journal.cli.share.parse.unknown = { $command }: error: 未知子命令 '{ $argument }'

journal.cli.share.parse.value = { $command }: error: { $flag } 需要一个值

journal.cli.share.provider.activity.unavailable = 活动摘要不可用：{ $detail }

journal.cli.share.provider.child.cleanup = { $primary }（清理：{ $cleanup }）

journal.cli.share.provider.child.exit = 退出码 { $code }

journal.cli.share.provider.child.exit.signal = 退出码 { $code }，信号 { $signal }

journal.cli.share.provider.child.invalid = 子进程响应无效（{ $status }）：{ $detail }；{ $stdin_closed_early_field }{ $early }；{ $stdout_field }{ $out }；{ $stderr_field }{ $err }

journal.cli.share.provider.child.process = 进程 I/O 失败：{ $primary }；{ $status_field }{ $status }；{ $stdin_closed_early_field }{ $early }；{ $stdout_field }{ $out }；{ $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = 进程 I/O 失败：{ $primary }；{ $status_field }{ $status }；{ $stdin_closed_early_field }{ $early }；{ $stdout_field }{ $out }；{ $stderr_field }{ $err }；{ $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = 协议 { $reason }（{ $status }）：{ $detail }；{ $stdin_closed_early_field }{ $early }；{ $stdout_field }{ $out }；{ $stderr_field }{ $err }

journal.cli.share.provider.child.signal = 信号 { $signal }

journal.cli.share.provider.child.status.unknown = 状态未知

journal.cli.share.provider.child.truncated = { $bytes } [已截断]

journal.cli.share.provider.child.unavailable = 不可用

journal.cli.share.provider.child.unexpected = 意外的子进程（{ $status }）；{ $stdin_closed_early_field }{ $early }；{ $stdout_field }{ $out }；{ $stderr_field }{ $err }

journal.cli.share.provider.entities.read = 无法读取实体：{ $detail }

journal.cli.share.provider.entity.invalid = 加载 journal 实体 { $entity } 失败：{ $detail }

journal.cli.share.provider.matching = 正在为 { $entity } 匹配 { $facet }/{ $day }/{ $activity }

journal.cli.share.provider.model.unconfigured = 尚未选择模型。在思考页选一个。

journal.cli.share.provider.person.absent = 这个 journal 里没有名为“{ $query }”的人

journal.cli.share.provider.person.ambiguous = “{ $query }”对应不止一个人（{ $people }）；使用实体 id

journal.cli.share.provider.presence.unavailable = 在场检查不可用：{ $detail }

journal.cli.share.provider.segment.unavailable = 段摘要不可用：{ $detail }

journal.cli.share.provider.talent.invalid = talent “{ $talent }”返回的 { $json } 无效：{ $error }

journal.cli.share.provider.talent.prepare = talent “{ $talent }”：{ $detail }

journal.cli.share.provider.talent.timeout.numeric = 配置“{ $talent }”声明的 { $timeout_s_field } 不是数字

journal.cli.share.provider.talent.timeout.range = 配置“{ $talent }”声明的 { $timeout_s_field } 超出支持范围

journal.cli.share.provider.talent.tokens = talent “{ $talent }”没有声明 { $max_output_tokens_field }

journal.cli.share.provider.talent.type = 不支持的 talent 类型：{ $kind }

journal.cli.share.provider.talent.unfinished = talent “{ $talent }”没有完成：{ $outcome }

journal.cli.share.startup.failed = { $command } 失败：{ $detail }

journal.cli.share.startup.runtime.current = 无法解析工作进程的可执行文件：{ $error }

journal.cli.share.startup.runtime.parent = 工作进程的可执行文件没有父目录：{ $path }

journal.cli.share.startup.runtime.root = 无法从可执行文件目录解析出安装根目录：{ $path }

journal.cli.share.startup.sibling.missing = { $command } 失败：缺少同级可执行文件 { $path }

journal.cli.share.startup.sibling.parent = { $command } 失败：当前可执行文件没有父目录

journal.cli.share.transport.child.inspect = 终止前检查子进程：{ $detail }

journal.cli.share.transport.child.reap = 回收子进程：{ $detail }

journal.cli.share.transport.child.retry = 重试回收子进程：{ $detail }

journal.cli.share.transport.child.terminate = 终止子进程：{ $detail }

journal.cli.share.transport.collector = { $pipe } 收集器：{ $detail }

journal.cli.share.transport.collector.panic = { $pipe } 收集器：线程因严重错误中止

journal.cli.share.transport.field.array = { $field } 必须是数组或 null

journal.cli.share.transport.field.boolean = { $field } 必须是布尔值

journal.cli.share.transport.field.optional = { $field } 必须是字符串或 null

journal.cli.share.transport.field.string = { $field } 必须是字符串

journal.cli.share.transport.field.strings = { $field } 只能包含字符串

journal.cli.share.transport.object = 记录必须是 { $json } 对象

journal.cli.share.transport.outcome = 响应结果不受支持

journal.cli.share.transport.pipe.missing = { $pipe } 管道不可用

journal.cli.share.transport.request.empty = { $contents } 不能为空

journal.cli.share.transport.request.overflow = { $overflow } 要求第一个内容部分是文本

journal.cli.share.transport.schema = 记录模式不受支持

journal.cli.share.transport.stdout.limit = { $stdout } 在 { $limit } 字节处被截断

journal.cli.share.transport.usage = { $usage } 为必填

journal.cli.share.transport.worker.channel = 管道工作线程的完成通知通道：{ $detail }

journal.cli.share.transport.worker.join = 等待 { $pipe } 工作线程结束时发现线程因严重错误中止

journal.cli.share.transport.worker.start = 启动 { $pipe } 工作线程：{ $detail }

journal.cli.share.transport.writer = { $stdin } 写入器：{ $detail }

journal.cli.share.transport.writer.panic = { $stdin } 写入器：线程因严重错误中止

journal.cli.share.usage.match = usage: { $syntax }

journal.cli.share.usage.package = usage: { $syntax }

journal.cli.share.usage.root = usage: { $syntax }

journal.cli.social.failed = 无法完成：{ $detail }

journal.cli.social.follow.done = 已关注 { $sharer } 与你共享的空间。

journal.cli.social.receive.added = { $activity_quantity ->
   *[other] { $sharer } 与你共享了 { $activities } 个新活动。
    }

journal.cli.social.receive.failed = 无法读取 { $sharer } 与你共享的空间：{ $detail }

journal.cli.social.receive.none = 没有来自 { $sharer } 的新内容。

journal.cli.social.receive.nothing = 你还没有关注任何空间。

journal.cli.social.receive.removed = { $activity_quantity ->
   *[other] { $sharer } 已停止共享 { $activities } 个活动，因此它们已从你的 journal 里消失。
    }

journal.cli.social.receive.updated = { $activity_quantity ->
   *[other] { $sharer } 更新了与你共享的 { $activities } 个活动。
    }

journal.cli.social.resolve.done = { $account } 是 { $did }，托管在 { $host }。

journal.cli.social.share.done = 已共享“{ $title }”。把这个空间的地址发给收到你分享的人，这样他们的 journal 就能关注它：{ $line_break }{ $space }

journal.cli.social.signed.out = 你未登录。从 { $sign_in } 开始

journal.cli.social.signin.declined = 登录被拒绝，因此没有任何改变。

journal.cli.social.signin.done = 已登录为 { $account }。

journal.cli.social.signin.expired = 登录未及时完成。再次运行命令即可重新开始。

journal.cli.social.signin.open = 要登录，在浏览器中打开此地址：{ $line_break }{ $address }

journal.cli.social.status.account = 已在 { $host } 上以 { $account } 登录。

journal.cli.social.status.memories = { $memory_quantity ->
   *[other] 保存着与你共享的 { $memories } 个活动。
    }

journal.cli.social.status.shares = { $share_quantity ->
   *[other] 正在共享 { $shares } 个活动。
    }

journal.cli.social.status.spaces = { $space_quantity ->
   *[other] 正在关注 { $spaces } 个空间。
    }

journal.cli.social.sync.current = 所有共享活动都已是最新。

journal.cli.social.sync.removed = { $activity_quantity ->
   *[other] 已撤下 { $activities } 个共享活动，这些活动已不在你的 journal 里。
    }

journal.cli.social.sync.updated = { $activity_quantity ->
   *[other] 已更新 { $activities } 个共享活动。
    }

journal.cli.social.unshare.done = 已停止共享该活动。它已从你曾共享它的所有空间中移除。

journal.cli.social.unshare.unknown = 该活动未共享。

journal.cli.social.usage = usage: { $syntax }{ $line_break }{ $line_break }通过你自己的 Atmosphere 账户上的空间，把你的 journal 中的一项活动共享给你选择的人，并关注别人与你共享的空间。你的 journal 把他们共享的内容与你自己的记忆分开保留。

journal.cli.speakers.backfill.error.flags.mismatch = 操作 { $operation_id } 的不可变回填旗标不匹配：预期 commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation }，实际 commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = 无效的回填旗标：{ $detail }

journal.cli.speakers.backfill.error.journal.root = journal 根准入失败：{ $error }

journal.cli.speakers.backfill.error.ledger = 账本操作失败：{ $error }

journal.cli.speakers.backfill.error.lock = 回填执行锁失败：{ $error }

journal.cli.speakers.backfill.error.not.found = 找不到回填操作：{ $id }

journal.cli.speakers.backfill.error.scan = 回填扫描失败：{ $error }

journal.cli.speakers.owner.voice.error.identity.invalid = 已配置的拥有者身份未获准入

journal.cli.speakers.owner.voice.error.no.candidate = 没有可用候选

journal.cli.speakers.owner.voice.error.no.saved.voice = 没有已保存的拥有者声音

journal.cli.speakers.owner.voice.error.stale.candidate = 候选项版本不匹配，或代次已过时

journal.cli.speakers.pool.error.centroid.width = 候选池质心向量维数不匹配

journal.cli.speakers.pool.error.lock = 候选池锁定失败：{ $error }

journal.cli.speakers.pool.error.read = 候选池读取失败：{ $error }

journal.cli.speakers.pool.error.write = 候选池写入失败：{ $error }

journal.cli.speakers.pool.refusal.days.unreadable = 无法补齐声音列表：无法列出 journal 中的日期

journal.cli.speakers.pool.refusal.format.unsupported = 声音列表补齐被拒绝：声音列表的格式是此版本无法追加的

journal.cli.speakers.pool.refusal.lock.timeout = 声音列表补齐被拒绝：声音列表锁已超时

journal.cli.speakers.pool.refusal.lock.timeout.kept = 声音列表补齐被拒绝：声音列表锁已超时；已添加的内容会保留

journal.cli.speakers.pool.refusal.pool.unreadable = 声音列表补齐被拒绝：无法读取声音列表

journal.cli.speakers.pool.refusal.pool.write.failed = 声音列表补齐被拒绝：无法写入声音列表

journal.cli.speakers.pool.refusal.pool.write.failed.kept = 声音列表补齐被拒绝：无法写入声音列表；已添加的内容会保留

journal.cli.speakers.pool.refusal.progress.invalid = 声音列表补齐被拒绝：补齐进度文件无效；从你的 journal 移除 awareness/speaker_candidates_backfill.json 会安全地重新开始补齐

journal.cli.speakers.pool.refusal.progress.unreadable = 声音列表补齐被拒绝：无法读取补齐进度文件；检查你的 journal 的 awareness 文件夹是否可读

journal.cli.speakers.pool.refusal.progress.write.failed = 声音列表补齐被拒绝：无法写入补齐进度文件

journal.cli.speakers.pool.refusal.progress.write.failed.kept = 声音列表补齐被拒绝：无法写入补齐进度文件；已添加的内容会保留

journal.cli.stats.arguments = usage: { $syntax }{ $line_break }{ $command }: error: 无法识别的参数：{ $argument }

journal.cli.stats.cause.facet = 分面存储错误：{ $detail }

journal.cli.stats.cause.invalid.day = 日期 { $day } 无效；应为 { $date_format } 格式的日历日期

journal.cli.stats.cause.io = 无法访问 { $path }：{ $detail }

journal.cli.stats.cause.path = journal 路径错误：{ $detail }

journal.cli.stats.cause.read = journal 读取错误：{ $detail }

journal.cli.stats.cause.schema = 统计校验失败：{ $schema } 为 { $actual }，预期为 { $expected }

journal.cli.stats.cause.timestamp = 统计校验失败：{ $timestamp } 不能为空

journal.cli.stats.cause.validation = 统计校验失败：{ $detail }

journal.cli.stats.cause.write = journal 原子写入错误：{ $detail }

journal.cli.stats.configuration = 加载 journal 的每日配置时出错：{ $error }

journal.cli.stats.day.cache = { $day } 的日缓存保存失败：{ $error }

journal.cli.stats.enumerate = 列出 journal 中的日期时出错：{ $error }

journal.cli.stats.help = usage: { $syntax }{ $line_break }{ $line_break }扫描 { $brand } journal 并生成统计{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }停用按天缓存（强制重新扫描所有天）{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }启用详细输出{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }启用调试日志

journal.cli.stats.overrides = 统计校验失败：从 { $path } 读取 talent 覆盖项失败

journal.cli.stats.publication.durable = 已发布；持久性不确定：{ $source }

journal.cli.stats.publication.observed = 已发布；观察不确定：{ $source }

journal.cli.stats.roots = journal-stats 失败：{ $error }

journal.cli.stats.saved = 统计已保存到 { $path }

journal.cli.stats.tokens.directory = 词元目录读取失败：{ $path }

journal.cli.stats.tokens.json = { $path } 中的词元用量记录不是有效的 { $json_format }：{ $error }

journal.cli.stats.tokens.load = { $path } 的词元缓存加载失败：{ $error }

journal.cli.stats.tokens.read = { $path } 的词元读取失败：{ $error }

journal.cli.stats.tokens.save = { $path } 的词元缓存保存失败：{ $error }

journal.cli.stats.validate = 校验 { $filename } 时出错：{ $error }

journal.cli.stats.write = 写入 { $filename } 时出错：{ $error }

journal.cli.stats.written = { $days ->
   *[other] 已将 { $days } 天的统计写入 { $path }
    }

journal.cli.streams.arguments = usage: { $syntax }{ $break }{ $command }: error: 无法识别的参数：{ $arguments }

journal.cli.streams.empty = 未找到流

journal.cli.streams.header.day = 最近一天

journal.cli.streams.header.name = 名称

journal.cli.streams.header.segment = 最近一段

journal.cli.streams.header.sequence = 序号

journal.cli.streams.header.type = 类型

journal.cli.streams.help = usage: { $syntax }{ $paragraph }检查并管理流身份{ $paragraph }位置参数：{ $break }{ $indent }{ $name_input }{ $name_space }要检查的流名称（省略则列出所有流）{ $paragraph }选项：{ $break }{ $indent }{ $help_input }{ $help_space }显示此帮助信息并退出{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }根据逐段标记重建流状态{ $break }{ $indent }{ $verbose_input }{ $verbose_space }启用详细输出{ $break }{ $indent }{ $debug_input }{ $debug_space }启用调试日志

journal.cli.streams.inspect.malformed = 无法读取流 { $path }：记录格式错误

journal.cli.streams.inspect.not.found = 未找到流：{ $name }

journal.cli.streams.list.error = 无法列出流：{ $error }

journal.cli.streams.marker.sequence = 无法读取标记 { $path }：序号无效

journal.cli.streams.marker.unreadable = 标记 { $path } 不可读：无法读取标记

journal.cli.streams.rebuild.empty = { $segment_quantity ->
   *[other] 未找到流（已扫描 { $segments } 段）
    }

journal.cli.streams.rebuild.result = { $stream_quantity ->
   *[other] 已从 { $segment_quantity ->
       *[other] { $segments } 段
    } 重建 { $streams } 个流：
    }

journal.cli.streams.record.malformed = 无法读取流记录 { $path }：记录格式错误

journal.cli.streams.repair.ahead = { $stream }：数据流状态中的序号领先于标记中的序号；未更改

journal.cli.streams.repair.locked = { $stream }：无法锁定 { $path }；未更改

journal.cli.streams.repair.malformed = { $stream }：{ $path } 处的流记录格式错误；未更改

journal.cli.streams.repair.missing = { $stream }：{ $path } 处没有流记录；未更改

journal.cli.streams.repair.write.failed = { $stream }：写入 { $path } 失败：原子发布失败

journal.cli.streams.segments.error = 无法列出段：{ $error }

journal.cli.streams.supervisor = journal 未在运行。用 '{ $command }' 启动并重试。

journal.cli.talent.compose.facet.missing = 找不到分面 '{ $facet }'

journal.cli.talent.compose.prompt.path.has.no.parent = talent { $talent }：提示词路径没有父目录

journal.cli.talent.compose.prompt.path.is.missing = talent { $talent }：提示词路径缺失

journal.cli.talent.compose.schema.directory.is.unavailable = talent { $talent }：模式目录不可用：{ $error }

journal.cli.talent.compose.schema.file.could.not.be.read = talent { $talent }：无法读取模式文件：{ $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = talent { $talent }：模式文件不是有效的 { $schema_format }：{ $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = talent { $talent }：模式文件不是有效的 { $json }：{ $path }

journal.cli.talent.compose.schema.file.not.found.cause = talent { $talent }：找不到模式文件：{ $error }

journal.cli.talent.compose.schema.file.not.found.path = talent { $talent }：找不到模式文件：{ $path }

journal.cli.talent.compose.schema.must.be.a.string.got = talent { $talent }：模式必须是字符串，实际为 { $type_name }：{ $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = talent { $talent }：模式路径指向 talent 目录之外：{ $path }

journal.cli.talent.compose.schema.path.must.be.relative = talent { $talent }：模式路径必须是相对路径：{ $path }

journal.cli.talent.compose.schema.path.must.not.contain = talent { $talent }：模式路径不能包含 '..'：{ $path }

journal.cli.talent.compose.settings = 读取 journal 配置失败：{ $detail }

journal.cli.talent.config.access.retired = 提示词 '{ $talent }' 设置了已停用的 { $access_tier }

journal.cli.talent.config.activities = 按活动安排的提示词 '{ $talent }' 必须有非空的 { $activities } 列表（要匹配的活动类型，或 { $all_types } 表示所有类型）。

journal.cli.talent.config.budget.invalid = 提示词 '{ $talent }' 的 { $max_output_tokens } { $value } 无效。预期为对照随附模型测得的正整数。

journal.cli.talent.config.budget.required = 提示词 '{ $talent }' 缺少必填的 { $max_output_tokens }。在随附模型上测量其最大输出，并声明该值的 1.5 倍，向上取整到 256 的倍数。

journal.cli.talent.config.budget.retired = 提示词 '{ $talent }' 声明了已停用的 { $thinking_budget }。思考只能在“思考”里设置，用于拥有者自己的模型。

journal.cli.talent.config.cwd.retired = 提示词 '{ $talent }' 设置了已停用的 { $cwd }

journal.cli.talent.config.frontmatter = 解析 { $path } 的前置信息失败

journal.cli.talent.config.output.required = 提示词 '{ $talent }' 已设置 type={ $generate }，但缺少必填的 { $output } 字段。

journal.cli.talent.config.priority = 已安排的提示词 '{ $talent }' 缺少必填的 { $priority } 字段。所有带 { $schedule } 的提示词都必须声明明确的优先级。

journal.cli.talent.config.read = 读取 { $path } 失败：{ $error }

journal.cli.talent.config.stat = 获取 { $path } 的文件状态失败：{ $error }

journal.cli.talent.config.stem = talent 文件名没有 { $encoding } 主名：{ $path }

journal.cli.talent.config.type.invalid = 提示词 '{ $talent }' 的类型 { $value } 无效。预期为 { $generate }。

journal.cli.talent.config.type.required = 提示词 '{ $talent }' 已设置 output，但缺少必填的 { $type } 字段。

journal.cli.talent.daily.accepted.response = 缺少已接受的响应

journal.cli.talent.daily.accepted.result = 缺少已接受的每日结果

journal.cli.talent.daily.artifact.before = 冲突：必需产物在提示词准备之后已改变

journal.cli.talent.daily.artifact.changed = 冲突：必需输出在准备之后已改变

journal.cli.talent.daily.artifact.snapshot = 缺少已冻结的必需产物快照

journal.cli.talent.daily.artifact.snapshot.invalid = 已冻结的产物快照无效：{ $error }

journal.cli.talent.daily.attempt.day = 缺少每日处理尝试对应的日期

journal.cli.talent.daily.attempt.day.invalid = 每日处理尝试对应的日期无效

journal.cli.talent.daily.attempt.mismatch = 每日 { $key } 不匹配

journal.cli.talent.daily.attempt.token = 缺少每日尝试令牌

journal.cli.talent.daily.commit.observer = 应为实体事实状态

journal.cli.talent.daily.commit.suggest = 应为实体建议状态

journal.cli.talent.daily.commit.text = 应为文本输出

journal.cli.talent.daily.facet.changed = 冲突：所属分面在提示词准备之后已改变

journal.cli.talent.daily.facet.identity = 缺少已冻结的分面身份

journal.cli.talent.daily.facet.path = 分面输出路径无效

journal.cli.talent.daily.maintenance.changed = 冲突：每日时间在提示词准备之后已改变

journal.cli.talent.daily.maintenance.output = 维护输出无效：{ $error }

journal.cli.talent.daily.maintenance.primary = 维护输出缺少主要维护时间

journal.cli.talent.daily.maintenance.snapshot = 缺少已冻结的每日时间快照

journal.cli.talent.daily.observer.changed = 冲突：观察在提示词准备之后已改变

journal.cli.talent.daily.observer.conflict = 冲突：{ $error }

journal.cli.talent.daily.observer.entity.gone = 冲突：观察实体已消失

journal.cli.talent.daily.observer.validation = 校验：{ $error }

journal.cli.talent.daily.output.outside = 每日输出在 journal 之外

journal.cli.talent.daily.output.path = 每日输出路径无效

journal.cli.talent.daily.owner.alias.claimed = 冲突：候选项转为实体所用的别名在准备后已被占用

journal.cli.talent.daily.owner.alias.target.detached = 冲突：别名目标不再关联

journal.cli.talent.daily.owner.identity.blocked.facet = 冲突：候选项转为实体所用的名称在此分面中已隐藏

journal.cli.talent.daily.owner.identity.blocked.hidden = 冲突：该实体已隐藏，因此其名称未更改

journal.cli.talent.daily.owner.identity.blocked.identity = 冲突：候选项转为实体所用的身份已隐藏

journal.cli.talent.daily.owner.identity.changed = 冲突：候选项转为实体后，其身份在准备之后已更改

journal.cli.talent.daily.owner.identity.deleted = 冲突：候选项转为实体后的身份在准备之后已删除

journal.cli.talent.daily.owner.identity.disappeared = 冲突：候选项转为实体所用的身份已不存在

journal.cli.talent.daily.owner.identity.map.group.lost = 冲突：要转为实体的 { $name } 匹配 { $directory }，但该目录已失去身份映射组

journal.cli.talent.daily.owner.identity.merged = 冲突：候选项转为实体后的身份在准备之后已并入其他身份

journal.cli.talent.daily.owner.identity.moved = 冲突：候选项转为实体后的身份在准备之后已移动

journal.cli.talent.daily.owner.identity.unreadable = 冲突：要转为实体的 { $name } 得出的实体 ID 为 { $slug }，但无法读取其身份 { $directory }

journal.cli.talent.daily.owner.merge.proposals.changed = 冲突：合并提议在准备之后已改变

journal.cli.talent.daily.owner.name.matches.multiple = 冲突：要转为实体的 { $name } 按名称匹配到 { $count } 个身份

journal.cli.talent.daily.owner.no.usable.entity.id = 冲突：要转为实体的 { $name } 没有可用的实体 ID

journal.cli.talent.daily.owner.owning.facet.changed.absent = 冲突：所属分面不再存在

journal.cli.talent.daily.owner.owning.facet.changed.invalid = 冲突：所属分面没有有效的稳定身份

journal.cli.talent.daily.owner.owning.facet.changed.replaced = 冲突：所属分面在准备之后已被替换

journal.cli.talent.daily.owner.principal.grant.refused.exists = 冲突：journal 拥有者已存在，因此此人未被标记

journal.cli.talent.daily.owner.principal.grant.refused.name = 冲突：已配置的拥有者名称不再与此人匹配

journal.cli.talent.daily.owner.principal.settings = 无法读取 journal 设置，因此此人未被标记为拥有者

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = 冲突：由候选项转成的实体已隐藏

journal.cli.talent.daily.owner.promoted.entity.blocked.name = 冲突：由候选项转成的实体 { $name } 已隐藏

journal.cli.talent.daily.owner.relationship.changed = 冲突：候选项转为实体后的关联关系在准备之后已更改

journal.cli.talent.daily.owner.relationship.occupied = 冲突：要转为实体的 { $name } 需要关系目录 { $relationship_dir }，但该目录已被占用

journal.cli.talent.daily.packet.absent = 每日尝试没有已冻结的数据包

journal.cli.talent.daily.packet.digest = 每日数据包摘要不匹配

journal.cli.talent.daily.packet.scope = 每日数据包范围不匹配

journal.cli.talent.daily.packet.talent = 每日数据包 talent 不匹配

journal.cli.talent.daily.parse.entities = 实体必须是数组

journal.cli.talent.daily.parse.output = 无法将输出解析为 JSON：{ $error }

journal.cli.talent.daily.publication.plan = 发布需要保留的生成结果和精确的已准备计划

journal.cli.talent.daily.publication.record = 缺少发布记录

journal.cli.talent.daily.response.malformed = 保留的每日响应格式错误

journal.cli.talent.daily.retry.scope = 每日重试范围已改变

journal.cli.talent.daily.review.aliases = 拟转为实体的检查项缺少别名

journal.cli.talent.daily.review.eligibility = 缺少已冻结的可检查项列表

journal.cli.talent.daily.review.hints = 缺少已冻结的检查提示

journal.cli.talent.daily.review.inputs = 缺少已冻结的检查准入输入

journal.cli.talent.daily.review.merges = 检查输出缺少 merges 字段

journal.cli.talent.daily.review.name = 已冻结的候选缺少名称

journal.cli.talent.daily.review.owner = 缺少已冻结的检查前记录状态

journal.cli.talent.daily.review.promotion = 缺少已冻结的候选项转为实体前的记录状态

journal.cli.talent.daily.review.promotion.changed = 冲突：提示词准备之后，候选项转为实体所依据的记录状态已更改

journal.cli.talent.daily.review.promotions = 检查输出缺少 promotions 字段

journal.cli.talent.daily.review.proposals = 缺少已冻结的提议状态

journal.cli.talent.daily.review.proposals.changed = 冲突：合并提议在提示词准备之后已改变

journal.cli.talent.daily.review.type = 已冻结的候选缺少类型

journal.cli.talent.daily.type = 不支持的 talent 类型：{ $kind }

journal.cli.talent.daily.validation.aliases = 验证：转为实体的候选项必须包含别名数组

journal.cli.talent.daily.validation.json = 校验：无效的 { $shape } JSON：{ $error }

journal.cli.talent.daily.validation.maintenance.missing = 验证：缺少主要维护时间

journal.cli.talent.daily.validation.maintenance.time = 验证：主要维护时间必须采用 HH:MM 格式

journal.cli.talent.daily.validation.merges = 验证：检查结果的 merges 字段必须是数组

journal.cli.talent.daily.validation.observer = 校验：entities:entity_observer 需要一个实体数组

journal.cli.talent.daily.validation.promotions = 验证：检查结果的 promotions 字段必须是数组

journal.cli.talent.daily.validation.suggest = 校验：建议实体必须是数组

journal.cli.talent.daily.write.contract = 不支持 { $talent } 的每日写入约定

journal.cli.talent.error.list.choice = usage: { $syntax }{ $line_break }{ $program }: error: argument { $flag }: 无效的选择：'{ $value }'（从 { $choices } 中选择）

journal.cli.talent.error.list.unknown = usage: { $syntax }{ $line_break }{ $program }: error: 无法识别的参数：{ $arguments }

journal.cli.talent.error.list.value = usage: { $syntax }{ $line_break }{ $program }: error: argument { $flag }: 需要一个参数

journal.cli.talent.error.log.required = usage: { $syntax }{ $line_break }{ $program }: error: 缺少必填参数：{ $arguments }

journal.cli.talent.error.logs.count = usage: { $syntax }{ $line_break }{ $program }: error: argument { $count_options }: 无效的整数值：'{ $value }'

journal.cli.talent.error.logs.value = usage: { $syntax }{ $line_break }{ $program }: error: argument { $flag }: 需要一个参数

journal.cli.talent.error.passages.required = usage: { $syntax }{ $line_break }{ $program }: error: 缺少必填参数：{ $arguments }

journal.cli.talent.error.passages.unknown = usage: { $syntax }{ $line_break }{ $program }: error: 无法识别的参数：{ $arguments }

journal.cli.talent.error.passages.value = usage: { $syntax }{ $line_break }{ $program }: error: argument { $flag }: 需要一个参数

journal.cli.talent.error.root.choice = usage: { $syntax }{ $line_break }{ $program }: error: argument { $subcommand }: 无效的选择：'{ $value }'（从 { $choices } 中选择）

journal.cli.talent.error.root.encoding = usage: { $syntax }{ $line_break }{ $program }: error: 参数不是有效的 { $encoding }

journal.cli.talent.error.root.unknown = usage: { $syntax }{ $line_break }{ $program }: error: 无法识别的参数：{ $arguments }

journal.cli.talent.error.show.required = usage: { $syntax }{ $line_break }{ $program }: error: 缺少必填参数：{ $arguments }

journal.cli.talent.error.show.unknown = usage: { $syntax }{ $line_break }{ $program }: error: 无法识别的参数：{ $arguments }

journal.cli.talent.error.show.value = usage: { $syntax }{ $line_break }{ $program }: error: argument { $flag }: 需要一个参数

journal.cli.talent.facet.malformed = { $path } 中的数据格式错误

journal.cli.talent.facet.malformed.line = { $path } 第 { $line } 行的数据格式错误

journal.cli.talent.facet.object = 分面声明不是对象：{ $path }

journal.cli.talent.floor.invalid.budget = { $budget } 缺失或无效

journal.cli.talent.floor.mismatch = { $entries ->
   *[other] 条目数不一致：解析出 { $entries } 条，但有 { $sources ->
   *[other] { $sources } 个条目来源
    }
    }

journal.cli.talent.help.list = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }显示此帮助信息并退出{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        按安排类型过滤{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        按来源过滤{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }包括已停用的提示词{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }输出为 { $jsonl }

journal.cli.talent.help.log = usage: { $syntax }{ $line_break }{ $line_break }位置参数：{ $line_break }  { $id } 智能体 ID{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }输出原始 { $jsonl }{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }展开事件详细信息

journal.cli.talent.help.logs = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }位置参数：{ $line_break }  { $agent } 过滤到指定智能体{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }显示此帮助信息并退出{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        要显示的运行次数（默认：20）{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }只显示这一天的运行{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }只显示按日安排的运行{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }只显示出错的运行{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }显示分组摘要

journal.cli.talent.help.passages = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           名称{ $line_break }{ $line_break }从活动 talent 读取的来源中复制精确摘录。{ $line_break }较短的来源单元整段保留，不调用模型；较长的{ $line_break }用一次补全来选择要复制的内容。摘录不会写入{ $line_break }journal；补全的用量会像其他补全一样记入日志。{ $line_break }{ $line_break }位置参数：{ $line_break }  { $name } 活动 talent 名称，例如 work 或 conversation{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }将摘录文档输出为 { $json }{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }活动的日期{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }活动的分面{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }活动 ID

journal.cli.talent.help.root = usage: { $syntax }{ $line_break }{ $line_break }查看 talent 提示词配置{ $line_break }{ $line_break }位置参数：{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list } 按安排分组列出提示词{ $line_break }    { $show } 显示指定提示词的详细信息{ $line_break }    { $passages } 从活动来源复制摘录{ $line_break }    { $logs } 显示最近的 talent 运行日志{ $line_break }    { $log } 显示一次智能体运行的事件{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }启用详细输出{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }启用调试日志

journal.cli.talent.help.show = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           名称{ $line_break }{ $line_break }位置参数：{ $line_break }  { $name } 提示词名称{ $line_break }{ $line_break }选项：{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }显示此帮助信息并退出{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }输出为 { $jsonl }{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }显示完整的提示词上下文（试运行模式）{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }提示词上下文的日期{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }按段安排的提示词所用的段{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }多分面提示词所用的分面{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }按活动安排的提示词所用的活动 ID{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }工具智能体的示例查询{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }显示完整内容，不截断

journal.cli.talent.hook.briefing.date.overflow = 简报日期超出上限

journal.cli.talent.hook.briefing.failed = 晨间简报前置钩子失败：{ $error }

journal.cli.talent.hook.budget = 准备好的请求超出按最小上下文容量计算的输入上限

journal.cli.talent.hook.daily.lookback = 每日安排的回溯超出 { $range }

journal.cli.talent.hook.day.invalid = 日期无效或无法解析：'{ $day }'

journal.cli.talent.hook.day.missing = 缺少日期

journal.cli.talent.hook.document.stream = 不是文档导入段

journal.cli.talent.hook.entity.minimum = { $entity } 的实体包至少有 { $count } 个字符；上限是 { $maximum }

journal.cli.talent.hook.entity.name = 缺少实体名称

journal.cli.talent.hook.entity.size = { $entity } 的实体包有 { $count } 个字符；上限是 { $maximum }

journal.cli.talent.hook.facet.missing = 缺少分面

journal.cli.talent.hook.facet.read = 无法读取分面 { $facet }：{ $error }

journal.cli.talent.hook.facets.list = 无法列出分面：{ $error }

journal.cli.talent.hook.facts.size = 实体事实上下文有 { $count } 个字符；上限是 { $maximum }

journal.cli.talent.hook.failure = { $phase } 钩子 '{ $stage }'，用于 talent '{ $talent }'：{ $detail }

journal.cli.talent.hook.identities.read = 无法读取实体身份：{ $error }

journal.cli.talent.hook.identity.object = 实体身份不是对象：{ $path }

journal.cli.talent.hook.lookup.control = 路径组件 '{ $candidate }' 无效：名称包含控制字符

journal.cli.talent.hook.lookup.dotcomponent = 路径组件 '{ $candidate }' 无效：{ $dot } 和 { $parent } 不是有效名称

journal.cli.talent.hook.lookup.empty = 路径组件 '{ $candidate }' 无效：名称为空

journal.cli.talent.hook.lookup.kind = { $path } 不是目录（{ $kind }）

journal.cli.talent.hook.lookup.layout = 直接布局要求流 "{ $default_stream }"，实际为 { $stream }

journal.cli.talent.hook.lookup.rootorprefix = 路径组件 '{ $candidate }' 无效：名称必须是单个相对组件

journal.cli.talent.hook.lookup.separator = 路径组件 '{ $candidate }' 无效：名称包含路径分隔符

journal.cli.talent.hook.possible.no.prompt = 此 talent 没有提示词

journal.cli.talent.hook.resolution.absent = 匹配项 { $ambiguity } 已确认指向实体 { $entity }，但本次匹配处理未找到该实体

journal.cli.talent.hook.resolution.hidden = 匹配项 { $ambiguity } 已确认指向实体 { $entity }，但该实体已隐藏

journal.cli.talent.hook.review.changed = 检查输入在准备期间已改变

journal.cli.talent.hook.stream.layout = 直接布局要求流 "{ $default_stream }"，实际为 "{ $stream }"

journal.cli.talent.hook.suggest.size = 实体建议上下文有 { $count } 个字符；上限是 { $maximum }

journal.cli.talent.hook.suggestions.array = 建议 JSON 缺少 { $entities } 数组

journal.cli.talent.hook.suggestions.json = { $path } 中的建议 JSON 无效：{ $error }

journal.cli.talent.hook.suggestions.missing = 缺少建议产物：{ $path }

journal.cli.talent.hook.sunday = 请求的日期 { $day } 不是星期日

journal.cli.talent.hook.transcript.bytes = 转写字节不是有效的 UTF-8

journal.cli.talent.hook.transcript.read = 无法读取转写 { $file }：{ $error }

journal.cli.talent.hook.transcript.utf8 = 转写 { $file } 不是 UTF-8：{ $error }

journal.cli.talent.hook.week.incomplete = 结束于 { $end } 的周在今天 { $today } 之前尚未结束

journal.cli.talent.last.age = { $age } 前

journal.cli.talent.last.age.duration = { $age } 前（{ $duration }）

journal.cli.talent.list.empty = 没有找到符合过滤条件的提示词。

journal.cli.talent.list.group.activity = 活动：

journal.cli.talent.list.group.cadence = 周期：

journal.cli.talent.list.group.daily = 每日：

journal.cli.talent.list.group.segment = 段：

journal.cli.talent.list.group.unscheduled = 未安排：

journal.cli.talent.list.group.weekly = 每周：

journal.cli.talent.list.header.last = 上次运行

journal.cli.talent.list.header.name = 名称

journal.cli.talent.list.header.tags = 标签

journal.cli.talent.list.header.title = 标题

journal.cli.talent.list.tag.disabled = 已停用

journal.cli.talent.list.tag.fail = 失败

journal.cli.talent.list.visible = { $count ->
   *[other] { $count } 个提示词（已隐藏 { $hidden } 个已停用的，使用 { $disabled_flag }）
    }

journal.cli.talent.log.event.thinking = 思考

journal.cli.talent.log.event.tool = 工具

journal.cli.talent.log.event.updated = 已更新

journal.cli.talent.log.missing = 找不到 talent 运行：{ $run }

journal.cli.talent.log.tokens = { $result } [{ $input } 入/{ $output } 出]

journal.cli.talent.logs.day.invalid = { $day_flag } 格式无效：{ $day }。应为 { $day_format }。

journal.cli.talent.logs.total = 合计

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = 结果不是 JSON 对象

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entities 不是列表

journal.cli.talent.outcome.observer.parse = 无法将结果解析为 JSON

journal.cli.talent.outcome.review.arrays = 结果缺少预期的数组

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = JSON 无效

journal.cli.talent.passages.generate = 提取来源摘录时无法找到 generate 程序：{ $error }

journal.cli.talent.passages.generate.missing = 提取来源摘录时无法找到 generate 程序：缺少同级可执行文件 { $path }

journal.cli.talent.passages.generate.parent = 提取来源摘录时无法找到 generate 程序：当前可执行文件没有父目录

journal.cli.talent.passages.incomplete = 有些来源单元没有摘录；见每个单元的结果

journal.cli.talent.passages.unavailable = 来源摘录不可用：{ $detail }

journal.cli.talent.passages.unit.failed = # 单元 { $index } · { $kind } · 没有摘录：{ $reason }

journal.cli.talent.passages.unit.failed.time = # 单元 { $index } · { $kind } · { $time } · 没有摘录：{ $reason }

journal.cli.talent.passages.unit.not.attempted = # 单元 { $index } · { $kind } · 未尝试

journal.cli.talent.passages.unit.not.attempted.time = # 单元 { $index } · { $kind } · { $time } · 未尝试

journal.cli.talent.passages.unit.passages = { $count ->
   *[other] # 单元 { $index } · { $kind } · { $count } 条摘录
    }

journal.cli.talent.passages.unit.passages.time = { $count ->
   *[other] # 单元 { $index } · { $kind } · { $time } · { $count } 条摘录
    }

journal.cli.talent.passages.verbatim = 逐字摘自来源：

journal.cli.talent.path.absolute = journal 路径必须是相对路径

journal.cli.talent.path.backslash = journal 路径必须使用正斜杠

journal.cli.talent.path.component = journal 路径含有无效组件

journal.cli.talent.path.day = 日期必须是 { $day_format }

journal.cli.talent.path.empty = journal 路径不能为空

journal.cli.talent.path.escape = { $relative } 超出了 journal 根目录（解析为 { $path }）

journal.cli.talent.path.unreadable = journal 路径不可读

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = 配置 '{ $name }' 声明的 { $timeout } 无效

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = 配置无效：必须有 { $type }、{ $day } 或 { $prompt }

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = 配置无效：{ $segment } 或 { $span } 需要 { $day }

journal.cli.talent.prepare.invalid.talent.type.kind = talent 类型无效：'{ $kind }'

journal.cli.talent.prepare.memory.incomplete = 私密记忆上下文不完整

journal.cli.talent.prepare.request.field.field.is.retired = 请求字段 '{ $field }' 已退役

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = 不允许覆盖 talent '{ $name }' 的请求字段 '{ $field }'（{ $declared } != { $requested }）

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = 不允许改写请求中的 '{ $field }'；思考的提供商和模型只能在思考页里配置

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = 不允许覆盖请求中的 '{ $field }'；每个 talent 使用自己配置的上限

journal.cli.talent.prepare.segment.missing = { $count ->
   *[other] 找不到段目录：{ $segments }
    }

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = talent '{ $name }' 在 frontmatter 里声明了 '{ $field }'；思考的提供商和模型只能在思考页里配置

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = talent '{ $name }' 在 frontmatter 里声明了 { $outbound_approval }；此字段只能来自启动配置，不能来自 talent 定义

journal.cli.talent.prepare.talent.name.not.found = 找不到 talent '{ $name }'

journal.cli.talent.prepare.talent.request.missing.name = talent 请求缺少名称

journal.cli.talent.preview.all.lines = （使用 { $full_flag } 查看全部 { $count } 行）

journal.cli.talent.preview.banner = 预览此 talent 运行时会发送的内容。按实际运行的方式组装，并且不会调用模型。

journal.cli.talent.preview.effective = 生效提示词：{ $talent }

journal.cli.talent.preview.empty = （空）

journal.cli.talent.preview.instruction = 指令

journal.cli.talent.preview.no.day = 未指定日期，预览中没有对应日期的段。传入 { $day_flag } { $day_format } 可将这些段加入预览。

journal.cli.talent.preview.omitted = { $count ->
   *[other] …（已省略 { $count } 行）
    }

journal.cli.talent.preview.omitted.legacy = …（已省略 { $count } 行）

journal.cli.talent.preview.prestep = 提示词预览无法组装此 talent：必需的前置步骤不可用。

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = 选择一项已完成的拥有者活动，而不是预期记录或 cogitate 记录。

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = 选择为此活动种类配置的 talent。

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = 选择会加载其活动来源的 talent。

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = 选择读取活动来源时不需要前置步骤的 talent。

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = 选择所需前置步骤在原生运行时中可用的 talent。

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = 选择安排为 { $schedule } 的 talent。

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = 选择保存在所请求日期和分面中的活动 ID。

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = 选择至少有一段的活动。

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = 只选 { $activity_flag } 或 { $segment_flag } 之一，不要两个都选。

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = 更正活动预览输入，然后重试：{ $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = 更正 talent 配置：{ $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = 使所选活动和 talent 符合条件，然后重试。

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = 使所选 talent 符合条件，然后重试。

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = 传入 { $day_flag } { $yyyymmdd }、{ $facet_flag } { $name } 和 { $activity_flag } ID。

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = 传入 { $day_flag } { $yyyymmdd }，并带上 { $activity_flag }。

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = 传入 { $facet_flag } { $name }，并带上 { $activity_flag }。

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = 移除所请求日期和分面中此 ID 的重复记录。

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = 修复活动时段，使每个段都是非空字符串。

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = 恢复可读的活动记录文件，然后重试：{ $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = 恢复一个可读的段目录，然后重试：{ $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = 恢复可读的段目录，然后重试：{ $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = 恢复所选活动段，然后重试。

journal.cli.talent.preview.skipped = 此 talent 不会运行：{ $reason }

journal.cli.talent.show.body = 正文：

journal.cli.talent.show.body.lines = { $count ->
   *[other] { $count } 行
    }

journal.cli.talent.show.hook = 提示词 '{ $talent }' 是钩子提示词，不能直接运行。

journal.cli.talent.show.missing = 找不到提示词：{ $talent }

journal.cli.talent.show.missing.path = 找不到提示词：{ $talent }{ $line_break }  已查看：{ $path }

journal.cli.talent.show.variables = 变量：

journal.cli.talent.startup.executable = talent 失败：无法检查当前可执行文件：{ $error }

journal.cli.talent.startup.package = talent 失败：无法找到已安装的 { $package } 包

journal.cli.talent.work.duration = Work 来源时长无效：{ $error }

journal.cli.talent.work.duration.range = Work 来源时长超出范围

journal.cli.talent.work.interval = Work 来源间隔无效：{ $error }

journal.cli.talent.work.interval.range = Work 来源间隔超出范围

journal.cli.talent.work.key = Work 来源段无效：{ $segment }

journal.cli.talent.work.read = 无法读取 Work 段结果：{ $error }

journal.cli.talent.work.unavailable = Work 来源段不可用：{ $day }/{ $segment }

journal.cli.top.crashed.attempts = { $name }（尝试：{ $attempts }）

journal.cli.top.crashed.crashed = { $name }（意外退出；尝试：{ $attempts }）

journal.cli.top.crashed.heading.attention = 需要处理的服务：

journal.cli.top.crashed.heading.crashed = 意外退出：

journal.cli.top.crashed.retrying = { $name }（正在重试；尝试：{ $attempts }）

journal.cli.top.error.apply = 无法将终端切换到原始模式：{ $detail }

journal.cli.top.error.journal.config = journal 配置：{ $detail }

journal.cli.top.error.screen = 无法切换到终端的备用屏幕：{ $detail }

journal.cli.top.error.stdin.not.tty = stdin 不是终端

journal.cli.top.error.stdout.not.tty = stdout 不是终端

journal.cli.top.error.terminal = 终端失败：{ $detail }

journal.cli.top.error.transport = 传输失败：{ $detail }

journal.cli.top.error.width = 终端宽度获取失败：{ $detail }

journal.cli.top.error.width.unavailable = 终端宽度不可用

journal.cli.top.footer.empty = q: 退出

journal.cli.top.footer.multi = ↑/↓: 导航  q: 退出


journal.cli.top.header.last.log = 最近日志

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = 用时

journal.cli.top.header.service = 服务

journal.cli.top.header.task = 任务

journal.cli.top.header.uptime = 运行时长

journal.cli.top.malformed.events = 格式错误的事件：{ $count }（{ $reason }）

journal.cli.top.observe.describe = 描述

journal.cli.top.observe.idle = [空闲]

journal.cli.top.observe.idle.locked = [空闲] 已锁定

journal.cli.top.observe.live.badge = [实时]

journal.cli.top.observe.recent = 最近：{ $segments }

journal.cli.top.observe.screencast = 屏幕录制 { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures = { $quantity ->
   *[other] { $count } 帧
    }

journal.cli.top.observe.transcribe = 转写

journal.cli.top.observe.voice = 声音 { $hits }

journal.cli.top.queued = 已排队：{ $commands }

journal.cli.top.reconnecting = （正在重新连接）

journal.cli.top.section.observe = 观察

journal.cli.top.section.think = 思考

journal.cli.top.section.thinking.health = 思考状态

journal.cli.top.task.status.failed = 失败

journal.cli.top.task.status.gone = 已结束，退出码未知

journal.cli.top.task.status.ok = 正常

journal.cli.top.think.agents = { $total_quantity ->
   *[other] { $completed }/{ $total } 次运行
    }

journal.cli.top.think.last.failed = { $failed } 失败

journal.cli.top.think.last.prefix = 上次：{ $success } 正常

journal.cli.top.think.segments = 段 { $completed }/{ $total }

journal.cli.top.thinking.checking = （正在检查）

journal.cli.top.thinking.unavailable = （状态不可用）

journal.cli.top.title = solstone 活动管理器

journal.cli.top.unknown = 未知

journal.cli.top.waiting.services = （正在等待服务）

journal.cli.top.waiting.status = （正在等待状态）

journal.cli.top.waiting.think = （正在等待思考）

journal.cli.maintenance.backup.prune.skipped.reason = 备份清理：已跳过 { $reason_field }{ $reason }

journal.cli.maintenance.backup.taken.over = 备份：你的 journal 的另一个副本接管了加密备份，因此这里已关闭。重新设置备份前先获取帮助：{ $support_link }

journal.cli.offload.stopped.binding.invalid = 移出本机已停止：你的 journal 与加密备份的连接被拒绝。

journal.cli.offload.stopped.binding.superseded = 移出本机已停止：你的 journal 的另一份副本已接管加密备份。

journal.cli.offload.stopped.broker.error = 移出本机已停止：{ $company } 运营的备份服务无法完成请求。

journal.cli.offload.stopped.broker.unreachable = 移出本机已停止：连不上 { $company } 运营的备份服务。


journal.cli.depict.input.kind = 不是图像：{ $path }。未做更改。改选图像文件。

journal.cli.describe.input.kind = 不是屏幕录制文件或图像：{ $path }。未做更改。改选视频或图像文件。

journal.cli.segment.help.move.limits = 如果有原始文件已移出本机并存入备份，这份录下的文件在取回这些原始文件之前无法移动：先运行 `{ $command }` 并带上这份录下的文件的日期。glow 不能移动到新位置，只能移回原来的位置。

journal.cli.segment.move.held.changed = 开始移动时，这份录下的文件之后又新增了另一份录下的文件，或者下一份录下的文件已移动。未做更改。再次运行同一条命令。

journal.cli.segment.move.held.destination = 你的备份仍保存着从 { $path } 处的录下的文件移出本机的原始文件，因此不能把任何内容移到那里。未做更改。改选其他日期或时间。如果要把录下的文件移回这里，先寻求帮助，在此之前保持备份原状：不要关闭备份，也不要更改备份目的地。

journal.cli.segment.move.held.source = { $path } 的部分原始文件已移出本机并存入备份，移动这份录下的文件会断开它与这些原始文件的关联。未做更改。要取回那天的原始文件，运行 `{ $command } { $day }`，再移动这份录下的文件。

journal.cli.segment.move.held.unknown = { $day } 的备份内容记录有一部分缺失或无法读取，因此你的 journal 无法判断移动这份录下的文件是否安全。未做更改。就这项问题寻求帮助，在此之前保持备份原状：不要关闭备份，也不要更改备份目的地。

journal.cli.segment.relocation.glow = 这是一个 glow，glow 不能移动到新位置，只能移回原来的位置。未做更改。

journal.cli.segment.relocation.successor = 下一份录下的文件不再紧随这一份之后，因此未改动下一份文件

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = 移出本机已停止：服务门户中尚未开启加密备份。

journal.cli.talent.hook.week.arguments = 使用 think --weekly 并搭配单个 --day 日期。

journal.cli.talent.hook.week.changed = 每周的第一天已更改。再次运行每周任务前，先在设置中检查国家/地区。

journal.cli.talent.hook.week.repair = 这项每周更正已不再等待处理。再次请求更正前，先检查已保存的页面。

journal.cli.talent.hook.week.start = { $day } 不是一周的第一天。使用 { $start } 作为第一天，或在设置中检查国家/地区。

journal.cli.talent.hook.week.unreadable = 你的 journal 无法检查 { $day } 对应的已保存周页面。重试前，先检查 reflections/weekly 中的文件。

journal.cli.talent.hook.week.wait = 你的 journal 无法更新从 { $day } 开始的那一周。重试前，先检查已保存的页面及任何待处理的更正。
