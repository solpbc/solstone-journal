journal.cli.about.os.release.unavailable = about：{ $release_file } 不可用：{ $error }

journal.cli.about.resource.unavailable = 无法读取 journal 的简介。确认你的 journal 正在运行，然后重试。

journal.cli.about.usage.journal = usage: { $syntax }

journal.cli.about.usage.remote = usage: { $syntax }

journal.cli.check.disk.error = 无法验证 { $path } 的可用空间：{ $message }

journal.cli.check.disk.free = { $path } 有 { $gb } GB 可用空间（需要 20 GB）

journal.cli.check.disk.low = journal 和本地模型至少需要 20 GB 可用空间——{ $path } 有 { $gb } GB

journal.cli.check.disk.overflow = 计算可用空间时发生溢出

journal.cli.check.feedback = 这份报告对你的电脑判断有误？欢迎提交补丁——{ $url }

journal.cli.check.gpu.absent = 没有找到可用的 GPU——随包提供的本地模型需要硬件 GPU

journal.cli.check.gpu.absent.linux = 没有找到可用的 GPU——随包提供的本地模型需要至少 6 GB 的硬件 GPU

journal.cli.check.gpu.cuda.integrity = CUDA 运行时完整性检查失败

journal.cli.check.gpu.low.linux = GPU { $gpu } 有 { $gb } GB——随包提供的本地模型至少需要 6 GB

journal.cli.check.gpu.low.windows = GPU { $gpu } 有 { $gb } GB；随包提供的本地模型至少需要 6 GB

journal.cli.check.gpu.nvidia = NVIDIA GPU，显存 { $gb } GB

journal.cli.check.gpu.nvidia.cpu = NVIDIA GPU，显存 { $gb } GB；模型在你的 GPU 上运行；在这台电脑上，转写在 CPU 上运行

journal.cli.check.gpu.nvidia.low = 这块 NVIDIA GPU 有 { $gb } GB——随包提供的本地模型至少需要 6 GB

journal.cli.check.gpu.nvidia.unknown = 检测到 NVIDIA GPU，但无法读取其显存——GPU 就绪情况未知

journal.cli.check.gpu.readiness.unknown = 无法确定 GPU 就绪情况：{ $error }

journal.cli.check.gpu.render.permission = { $path } 下有 GPU 渲染节点，但当前用户无法打开。运行 "{ $repair }" 将当前用户加入 render 组，然后退出登录并重新登录，再运行一次 "{ $command }"

journal.cli.check.gpu.unified = NVIDIA GPU，统一内存 { $gb } GB

journal.cli.check.gpu.unified.cpu = NVIDIA GPU，统一内存 { $gb } GB；模型在你的 GPU 上运行；在这台电脑上，转写在 CPU 上运行

journal.cli.check.gpu.unknown = 无法读取 GPU 内存。本地思考至少需要 6 GB

journal.cli.check.gpu.vulkan = Vulkan GPU { $gpu } 有 { $gb } GB 显存

journal.cli.check.gpu.vulkan.cpu = Vulkan GPU { $gpu } 有 { $gb } GB 显存；模型在你的 GPU 上运行；在这台电脑上，转写在 CPU 上运行

journal.cli.check.gpu.vulkan.incomplete = 没有找到 NVIDIA GPU，并且 Vulkan 探测没有完成——GPU 就绪情况未知

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = 磁盘

journal.cli.check.label.gpu = gpu

journal.cli.check.label.memory = 内存

journal.cli.check.label.platform = 平台

journal.cli.check.label.ram = ram

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [受阻]

journal.cli.check.marker.ok = [正常]

journal.cli.check.marker.unknown = [未知]

journal.cli.check.marker.warn = [警告]

journal.cli.check.memory.available = 总内存足够，但目前只有 { $gb } GB 空闲——先关闭一些应用，再加载本地模型

journal.cli.check.memory.eligible = { $gb } GB 内存达到了 16 GB 的最低要求

journal.cli.check.memory.minimum = 随包提供的本地模型要求 Apple Silicon 至少有 16 GB 内存（这台 Mac 现有 { $gb } GB）

journal.cli.check.memory.unknown = 无法核对可用内存

journal.cli.check.overall.blocked = 尚未就绪——这台电脑还不能运行随包提供的本地模型。

journal.cli.check.overall.ready = 就绪——下一步安装 journal：见 { $file }

journal.cli.check.overall.warning = 基本就绪（见上方警告）——你可以安装 journal：见 { $file }

journal.cli.check.platform.apple = Apple Silicon macOS（arm64）

journal.cli.check.platform.intel = 不支持 Intel Mac——使用 Apple Silicon Mac，或在受支持的 Linux 上运行 journal。

journal.cli.check.platform.linux = Linux（{ $arch }）

journal.cli.check.platform.unsupported = { $os }/{ $arch } 还不能运行随包提供的本地模型。受支持的平台是 apple silicon macos、x86_64/aarch64 linux 和 x86_64/aarch64 windows。

journal.cli.check.platform.windows = Windows（{ $arch }）

journal.cli.check.ram.low = { $gb } GB 系统内存偏低——建议至少 8 GB

journal.cli.check.ram.total = { $gb } GB 系统内存

journal.cli.check.ram.unknown = 无法核实系统内存

journal.cli.check.title = { $command }——这台电脑能否用随包提供的本地模型运行 journal？

journal.cli.doctor.backlog.backfill.consolidation.failed = 更早的历史实体更新失败：{ $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = 先解决上面的错误。若 { $path } 存在，将其移除，然后重启你的 journal 再试一次

journal.cli.doctor.backlog.backfill.consolidation.unreadable = 无法读取更早的历史实体更新状态：{ $error }

journal.cli.doctor.backlog.band = { $recording_count ->
   *[other] 第 { $band } 档：{ $recordings } 段已就绪 / 剩余 { $recordings_left } 段，{ $outputs } { $output_count ->
   *[other] 项每日产出

}已就绪 / 剩余 { $outputs_left } 项，剩余 { $activities } { $activity_count ->
   *[other] 项活动

}，{ $requests } { $request_count ->
   *[other] 项拥有者请求

}，{ $permission } 项在等权限，{ $prerequisites } 项在等前置条件
}

journal.cli.doctor.backlog.caught = 已全部跟上

journal.cli.doctor.backlog.caught.capped = { $day_count ->
   *[other] 已全部跟上；{ $days } 天已处理完，涉及 { $unit_count ->
   *[other] 个有上限的每日单元

}
}

journal.cli.doctor.backlog.change.recorded = { $name } 在 { $location } 记录了一项更改。重新处理当天的数据前，先解决这项已记录的更改

journal.cli.doctor.backlog.change.started = { $name } 可能已在 { $location } 开始更改，但未确认完成。重新处理前，先解决这项尚在进行的更改

journal.cli.doctor.backlog.checked = 已检查近期工作

journal.cli.doctor.backlog.checked.capped = { $day_count ->
   *[other] 已检查近期工作；{ $days } 天已处理完，涉及 { $unit_count ->
   *[other] 个有上限的每日单元

}
}

journal.cli.doctor.backlog.deferred = { $name } 在 { $location }停止；本地日期变更后，可在之后的一次运行中重试

journal.cli.doctor.backlog.deferred.reason = { $name } 在 { $location }停止，原因：{ $reason }；本地日期变更后，可在之后的一次运行中重试

journal.cli.doctor.backlog.eligible = { $name } 在 { $location }停止；下次符合条件时可重试

journal.cli.doctor.backlog.eligible.reason = { $name } 在 { $location }停止，原因：{ $reason }；下次符合条件时可重试

journal.cli.doctor.backlog.empty.date = 无

journal.cli.doctor.backlog.exhausted = { $name } 在 { $location }自动重试后停止；运行 { $command }

journal.cli.doctor.backlog.exhausted.reason = { $name } 在 { $location }自动重试后停止，原因：{ $reason }；运行 { $command }

journal.cli.doctor.backlog.hold.retry = { $day }：{ $reason }（重试 { $unit }）

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
   *[other] 已检查 { $total } 天中的 { $inspected } 天，范围从 { $oldest } 到 { $newest }，截至 { $as_of }；{ $bands }；检查不完整；暂留：{ $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
   *[other] 已检查 { $total } 天中的 { $inspected } 天，范围从 { $oldest } 到 { $newest }，截至 { $as_of }；{ $bands }；检查不完整
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
   *[other] 已检查 { $total } 天中的 { $inspected } 天，范围从 { $oldest } 到 { $newest }，截至 { $as_of }；{ $bands }；检查不完整；上次已知进度；暂留：{ $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
   *[other] 已检查 { $total } 天中的 { $inspected } 天，范围从 { $oldest } 到 { $newest }，截至 { $as_of }；{ $bands }；检查不完整；上次已知进度
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
   *[other] 已检查 { $total } 天中的 { $inspected } 天，范围从 { $oldest } 到 { $newest }，截至 { $as_of }；{ $bands }；整个 journal 的检查；暂留：{ $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
   *[other] 已检查 { $total } 天中的 { $inspected } 天，范围从 { $oldest } 到 { $newest }，截至 { $as_of }；{ $bands }；整个 journal 的检查
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
   *[other] 已检查 { $total } 天中的 { $inspected } 天，范围从 { $oldest } 到 { $newest }，截至 { $as_of }；{ $bands }；整个 journal 的检查；上次已知进度；暂留：{ $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
   *[other] 已检查 { $total } 天中的 { $inspected } 天，范围从 { $oldest } 到 { $newest }，截至 { $as_of }；{ $bands }；整个 journal 的检查；上次已知进度
}

journal.cli.doctor.backlog.pending = 待处理：{ $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
   *[other] { $pending } 天待处理，{ $stuck } { $stuck_count ->
   *[other] 天

} 卡住了
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
   *[other] { $pending } 天待处理，{ $stuck } { $stuck_count ->
   *[other] 天

} 卡住了；最早未完成日期为 { $day }
}

journal.cli.doctor.backlog.resolve = { $name } 在 { $location }停止；重新处理过去某一天的数据前，先解决冲突

journal.cli.doctor.backlog.resolve.reason = { $name } 在 { $location }停止，原因：{ $reason }；重新处理过去某一天的数据前，先解决冲突

journal.cli.doctor.backlog.retry = { $name } 在 { $location }停止；运行 { $command }

journal.cli.doctor.backlog.retry.reason = { $name } 在 { $location }停止，原因：{ $reason }；运行 { $command }

journal.cli.doctor.backlog.review.started = { $name } 可能已在 { $location } 开始更改实体检查结果，但未确认完成。重新处理前，先解决这项尚在进行的更改

journal.cli.doctor.backlog.stuck = 卡住了：{ $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
   *[other] 已完成的 { $days } { $day_count ->
   *[other] 天

}中，有 { $activities } 项活动未能处理完
}

journal.cli.doctor.backlog.unknown = 未知：{ $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
   *[other] 无法完全确定；{ $days } 天未知
}

journal.cli.doctor.backup.association = { $association ->
   [unbound] 设置关联未知；仅有历史记录
   [unknown] 当前设置关联不可用
   [superseded] 已被取代的设置；仅有历史记录
   [current] 与所选设置一致
   *[invalid] 已保存的设置关联不可用
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
   [success] 备份已开启；最近一次已保存的尝试：{ $date } 复制成功；有些文件没有复制；{ $history }；{ $association }
   [incomplete] 备份已开启；最近一次已保存的尝试：{ $date } 复制未完成；有些文件没有复制；{ $history }；{ $association }
   *[failed] 备份已开启；最近一次已保存的尝试：{ $date } 失败；有些文件没有复制；{ $history }；{ $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
   [success] 备份已开启；最近一次已保存的尝试：{ $date } 复制成功；仓库已锁定；{ $history }；{ $association }
   [incomplete] 备份已开启；最近一次已保存的尝试：{ $date } 复制未完成；仓库已锁定；{ $history }；{ $association }
   *[failed] 备份已开启；最近一次已保存的尝试：{ $date } 失败；仓库已锁定；{ $history }；{ $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
   [success] 备份已开启；最近一次已保存的尝试：{ $date } 复制成功；{ $history }；{ $association }
   [incomplete] 备份已开启；最近一次已保存的尝试：{ $date } 复制未完成；{ $history }；{ $association }
   *[failed] 备份已开启；最近一次已保存的尝试：{ $date } 失败；{ $history }；{ $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
   [success] 备份已开启；最近一次已保存的尝试：{ $date } 复制成功；备份密钥被拒绝；{ $history }；{ $association }
   [incomplete] 备份已开启；最近一次已保存的尝试：{ $date } 复制未完成；备份密钥被拒绝；{ $history }；{ $association }
   *[failed] 备份已开启；最近一次已保存的尝试：{ $date } 失败；备份密钥被拒绝；{ $history }；{ $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
   [success] 备份已开启；最近一次已保存的尝试：{ $date } 复制成功；已超时；{ $history }；{ $association }
   [incomplete] 备份已开启；最近一次已保存的尝试：{ $date } 复制未完成；已超时；{ $history }；{ $association }
   *[failed] 备份已开启；最近一次已保存的尝试：{ $date } 失败；已超时；{ $history }；{ $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
   [success] 备份已开启；最近一次已保存的尝试：{ $date } 复制成功；原因未知；{ $history }；{ $association }
   [incomplete] 备份已开启；最近一次已保存的尝试：{ $date } 复制未完成；原因未知；{ $history }；{ $association }
   *[failed] 备份已开启；最近一次已保存的尝试：{ $date } 失败；原因未知；{ $history }；{ $association }
}

journal.cli.doctor.backup.date.unknown = 未知日期

journal.cli.doctor.backup.details = 在你的 journal 里打开备份或状态以查看详细信息

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
   *[other] 上一次成功的副本（历史记录）：快照 { $snapshot }（{ $date }），距今时间： { $seconds } 秒；副本不完整，有些文件没有复制；当前覆盖范围和校验结果未知
}

journal.cli.doctor.backup.history.incomplete.undated = 上一次成功的副本（历史记录）：快照 { $snapshot }（{ $date }），距今时间：未知；副本不完整，有些文件没有复制；当前覆盖范围和校验结果未知

journal.cli.doctor.backup.history.success.dated = { $quantity ->
   *[other] 上一次成功的副本（历史记录）：快照 { $snapshot }（{ $date }），距今时间： { $seconds } 秒；当前覆盖范围和校验结果未知
}

journal.cli.doctor.backup.history.success.undated = 上一次成功的副本（历史记录）：快照 { $snapshot }（{ $date }），距今时间：未知；当前覆盖范围和校验结果未知

journal.cli.doctor.backup.history.unknown = 上次成功复制的情况未知

journal.cli.doctor.backup.invalid.history = 备份已开启；已保存的状态不可用；{ $history }

journal.cli.doctor.backup.paused.history = 你从 { $date } 起暂停了备份；{ $history }

journal.cli.doctor.backup.snapshot.unknown = 未知

journal.cli.doctor.backup.status.invalid.pause = 备份状态不可用：暂停设置无效

journal.cli.doctor.backup.status.invalid.settings = 备份状态不可用：备份设置无效

journal.cli.doctor.backup.status.invalid.switch = 备份状态不可用：on/off 设置无效

journal.cli.doctor.backup.status.no.attempt = 备份已开启；没有已保存的尝试

journal.cli.doctor.backup.status.off = 备份已关闭

journal.cli.doctor.backup.status.unavailable.journal = 备份状态不可用：journal 无法读取

journal.cli.doctor.backup.status.unavailable.settings = 备份状态不可用：设置无法读取

journal.cli.doctor.backup.status.unconfigured = 尚未配置备份

journal.cli.doctor.brain.age.unknown = 未知

journal.cli.doctor.brain.no.component = 无

journal.cli.doctor.brain.report = { $headline }；{ $state_key }={ $state }；{ $reason_key }={ $reason }；{ $component_key }={ $component }；{ $age_key }={ $age }

journal.cli.doctor.brain.unknown = 未知：brain 状态不可用

journal.cli.doctor.brain.unknown.reason = 未知：{ $reason }

journal.cli.doctor.capture.health.active = { $rollup }；每台曾向你的 journal 添加内容的设备上，{ $brand } 应用都是最新版本

journal.cli.doctor.capture.health.data.unavailable = { $rollup }；设备活动不可用

journal.cli.doctor.capture.health.inspect = 打开 { $health_path } 以检查每台设备

journal.cli.doctor.capture.health.no.senders = { $rollup }；{ $brand } 应用还没有向你的 journal 添加任何内容

journal.cli.doctor.capture.health.quiet = { $rollup }；未记录到上传被拒绝。最近送达时间见设备列表

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }；设备列表不可用

journal.cli.doctor.capture.recent = { $client } 上的 { $brand } 应用最近一次添加内容是在 { $hours } 小时前

journal.cli.doctor.capture.recent.sources = { $quantity ->
   *[other] { $client } 上的 { $brand } 应用最近一次添加内容是在 { $hours } 小时前（需要处理的来源：{ $sources }）
}

journal.cli.doctor.capture.rollup = { $rollup }；{ $devices }

journal.cli.doctor.capture.sources = { $client } 上的 { $brand } 应用添加以下来源的内容时遇到问题：{ $sources }

journal.cli.doctor.capture.trouble = { $client } 上的 { $brand } 应用添加内容时遇到问题

journal.cli.doctor.capture.trouble.sources = { $quantity ->
   *[other] { $client } 上的 { $brand } 应用添加内容时遇到问题（需要处理的来源：{ $sources }）
}

journal.cli.doctor.check.deferred = 已延后的检查集合：{ $set }

journal.cli.doctor.client.binding.active = active client records={ $records }; unbound=0; { $certificate_term } 绑定是权威来源

journal.cli.doctor.client.delivery.stall.activity.unavailable = 设备活动不可用

journal.cli.doctor.client.delivery.stall.inspect = 打开 { $health_path } 以检查被拒绝的上传

journal.cli.doctor.client.delivery.stall.list.unavailable = 设备列表不可用

journal.cli.doctor.client.delivery.stall.no.senders =  { $brand } 应用还没有向你的 journal 添加任何内容

journal.cli.doctor.client.delivery.stall.quiet = 未记录到上传被拒绝。最近送达时间见设备列表

journal.cli.doctor.client.ingest.health.healthy = 没有设备的数据接收失败

journal.cli.doctor.client.ingest.health.rejection = 接收设备 { $device } 的数据失败：{ $reason }，自 { $since } 起已发生 { $attempts } 次

journal.cli.doctor.client.ingest.health.repair = 更新或重启设备，然后确认一次有效上传清除了拒绝状态

journal.cli.doctor.client.transport.refusal.healthy = 过去 7 天没有设备的请求被拒绝

journal.cli.doctor.client.transport.refusal.repair = 连接仍在，只是正忙。如果反复出现，报告

journal.cli.doctor.clients.ledger.unavailable = 已授权客户端账本不可用：{ $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = 服务配置目录不可写：{ $path }

journal.cli.doctor.config.dir.readable.config.will.create = 主目录可写；安装将会创建 { $path }

journal.cli.doctor.config.dir.readable.config.writable = 主目录和服务配置目录可写（{ $path }）

journal.cli.doctor.config.dir.readable.home.missing = 主目录不存在：{ $path }

journal.cli.doctor.config.dir.readable.home.unusable = 主目录未同时具备读写权限：{ $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = 无法定位拥有者基目录：{ $error }

journal.cli.doctor.config.dir.readable.owner.windows = Windows 的拥有者基目录只能在 Windows 上读取

journal.cli.doctor.config.restore = 修复 { $config_file }，或从备份恢复该文件

journal.cli.doctor.context.failed = doctor 解析上下文失败：{ $error }

journal.cli.doctor.default.stt.ready.backend = 已配置的后端是 { $backend }；parakeet 就绪情况不适用

journal.cli.doctor.default.stt.ready.download = { $coreml } parakeet 模型尚未下载——用以下命令获取：{ $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = parakeet 模型已就绪，路径是 { $path }

journal.cli.doctor.default.stt.ready.unsupported = 此平台不支持 parakeet

journal.cli.doctor.delivery.rejected = journal 拒绝了来自 { $client } 的一次上传

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
   *[other] journal 拒绝了来自 { $client } 的一次上传（需要处理的来源：{ $sources }）
}

journal.cli.doctor.device.day.listing.chronicle.error = 设备流不可用：chronicle 无法读取：{ $error }

journal.cli.doctor.device.day.listing.continuity.error = 设备流不可用：流连续性无法读取：{ $error }

journal.cli.doctor.device.day.listing.continuity.malformed = 设备流不可用：流连续性无法读取：连续性记录格式错误或不受支持

journal.cli.doctor.device.day.listing.fault = 日期 { $day }，流 { $stream }，设备 { $device }：{ $reason }

journal.cli.doctor.device.day.listing.readable = journal 可以读取每台已绑定设备最近 { $days } 天的数据

journal.cli.doctor.device.day.listing.record.line = 设备流不可用：流注册表无法读取。流记录 { $record } 格式错误：{ $path } 第 { $line } 行的数据格式错误

journal.cli.doctor.device.day.listing.record.malformed = 设备流不可用：流注册表无法读取。流记录 { $record } 格式错误：{ $path } 中的数据格式错误

journal.cli.doctor.device.day.listing.registry.error = 设备流不可用：流注册表无法读取：{ $error }

journal.cli.doctor.device.day.listing.repair = 设备同步该日数据时，会收到 journal 无法读取该日数据的提示；2026-09 修复前的 { $brand } 应用会显示为离线。检查所列流目录中的段及其 { $events_file }

journal.cli.doctor.device.day.listing.streams.unbound = 没有绑定的设备流

journal.cli.doctor.device.refusal.count = { $quantity ->
   *[other] 设备 { $device } 的请求被拒绝：{ $reason }，截至 { $last_seen } 共 { $attempts } 次
}

journal.cli.doctor.devices.absent = 没有已注册的设备

journal.cli.doctor.devices.more = { $devices }{ $separator }另有 { $extra } 台

journal.cli.doctor.devices.unavailable = 设备记录不可用：{ $error }

journal.cli.doctor.disk.space.layout.unsupported = 解析得到的安装根目录不是布局安装树

journal.cli.doctor.disk.space.package.install = 通过软件包安装的版本会在原处更新，因此不需要第二份副本

journal.cli.doctor.disk.space.root.unresolved = 无法从安装 bin 目录解析安装根目录：{ $path }

journal.cli.doctor.disk.space.size.overflow = 计算 { $path } 下安装目录树的大小时发生溢出

journal.cli.doctor.disk.space.size.unreadable = 无法计算 { $path } 下安装目录树的大小：{ $error }

journal.cli.doctor.disk.space.space.available = 存放 { $path } 的文件系统有 { $free_gib } { $gib } 可用空间（此安装的第二份副本加上预留空间需要 { $required_gib } { $gib }）

journal.cli.doctor.disk.space.space.inspect = 无法检查 { $path } 的可用空间：{ $error }

journal.cli.doctor.disk.space.space.low = 存放 { $path } 的文件系统只剩 { $free_gib } { $gib } 可用空间；此安装的第二份副本加上预留空间需要 { $required_gib } { $gib }

journal.cli.doctor.disk.space.space.unreadable = 可用空间无法读取，位置是 { $path }

journal.cli.doctor.durability.action.recovered = 无需处理：恢复出来的记录留在原始文件旁边，并列在这里

journal.cli.doctor.durability.action.refused = 这个问题解决前，journal 不会启动。上面每一行都说明该问题会在电脑重启后消失，还是需要协助解决

journal.cli.doctor.durability.action.unreadable = 检查“无法查看”下面的路径；恢复出来的记录留在原始文件旁边，并列在这里

journal.cli.doctor.durability.admission.helper = { $finding ->
   [exited] 第 { $generation } 代准入 { $admission }：辅助进程 { $identity }，已退出
   [escalated] 第 { $generation } 代准入 { $admission }：辅助进程 { $identity }，已退役（已升级处置）
   [retired] 第 { $generation } 代准入 { $admission }：辅助进程 { $identity }，已退役
   [unacknowledged] 第 { $generation } 代准入 { $admission }：辅助进程 { $identity }，从未确认
   [spawn] 第 { $generation } 代准入 { $admission }：辅助进程 { $identity }，启动失败
   [unidentified] 第 { $generation } 代准入 { $admission }：辅助进程 { $identity }，身份未识别
   [rejected] 第 { $generation } 代准入 { $admission }：辅助进程 { $identity }，已拒绝并回收
   *[reused] 第 { $generation } 代准入 { $admission }：辅助进程 { $identity }，PID 已由另一用户重用
}

journal.cli.doctor.durability.admission.service = { $finding ->
   [exited] 第 { $generation } 代准入 { $admission }：服务 { $identity }，已退出
   [escalated] 第 { $generation } 代准入 { $admission }：服务 { $identity }，已退役（已升级处置）
   [retired] 第 { $generation } 代准入 { $admission }：服务 { $identity }，已退役
   [unacknowledged] 第 { $generation } 代准入 { $admission }：服务 { $identity }，从未确认
   [spawn] 第 { $generation } 代准入 { $admission }：服务 { $identity }，启动失败
   [unidentified] 第 { $generation } 代准入 { $admission }：服务 { $identity }，身份未识别
   [rejected] 第 { $generation } 代准入 { $admission }：服务 { $identity }，已拒绝并回收
   *[reused] 第 { $generation } 代准入 { $admission }：服务 { $identity }，PID 已由另一用户重用
}

journal.cli.doctor.durability.clean = 没有可报告的恢复记录

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
   *[other] 没有可报告的恢复记录；最新的一次运行（第 { $generation } 代）仍有 { $launches } 次启动待处理
}

journal.cli.doctor.durability.closed = { $quantity ->
   *[other] 启动第 { $successor } 代时结束了第 { $generation } 代（unix { $time }）：{ $total } 次准入，{ $exited } 次已退出，{ $retired } 次由 journal 停止，{ $never } 次从未准入
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
   *[other] 启动第 { $successor } 代时结束了第 { $generation } 代（unix { $time }）：{ $total } 次准入，{ $exited } 次已退出，{ $retired } 次由 journal 停止，{ $never } 次从未准入；自那以后电脑重启过
}

journal.cli.doctor.durability.heading.aside = 暂留的状态记录（{ $count }）：

journal.cli.doctor.durability.heading.closed = 由后续启动结束的运行（{ $count }）：

journal.cli.doctor.durability.heading.refused = 被拒绝的启动（{ $count }）：

journal.cli.doctor.durability.heading.unreadable = 无法查看（{ $count }）：

journal.cli.doctor.durability.heading.unresolved = 未正常停止的运行（{ $count }）：

journal.cli.doctor.durability.more = …另有 { $count } 项

journal.cli.doctor.durability.outstanding = { $quantity ->
   *[other] 最新的一次运行（第 { $generation } 代）仍有 { $launches } 次启动待处理
}

journal.cli.doctor.durability.refusal.restart = 第 { $generation } 代：退役操作启动的进程记录已丢失，journal 因此无法启动。重启电脑后可解除此限制

journal.cli.doctor.durability.refusal.support = 第 { $generation } 代：退役操作启动的进程记录已丢失，journal 因此无法启动。此限制不会自行解除，需要支持人员协助

journal.cli.doctor.durability.unresolved = 第 { $generation } 代：{ $reason }

journal.cli.doctor.executable.directory = 无法确定可执行文件目录：{ $path }

journal.cli.doctor.execution.error = 检查执行失败：{ $kind }

journal.cli.doctor.execution.error.detail = 检查执行失败：{ $kind }：{ $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
   *[other] 活动列表中缺少这些段；用 "{ $doctor_command }" 检查分面声明，用 "{ $logs_command }" 查看最近的 sense 运行
}

journal.cli.doctor.facet.no.active = 最近几天没有活动段

journal.cli.doctor.facet.routed = { $active_quantity ->
   *[other] 自 { $since } 起的 { $active } 个活动段中，有 { $routed } 个已归入分面
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
   *[other] 自 { $since } 起的 { $active } 个活动段中，有 { $unrouted } 个 { $unrouted_quantity ->
   *[other] 未归入任何分面

}
}

journal.cli.doctor.help = usage: { $syntax }{ $line_break }{ $line_break }运行 { $brand } 诊断。{ $line_break }{ $line_break }选项：{ $line_break }{ $indent }{ $help_option }{ $help_gap }显示此帮助信息并退出{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }打印每一项检查结果{ $line_break }{ $indent }{ $json_option }{ $json_gap }输出 JSON 而不是文本{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }输出一行一个 JSON 的事件，而不是文本{ $line_break }{ $indent }{ $port_option }{ $port_gap }要探测的端口（默认：{ $port }）{ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }运行设置就绪检查组{ $line_break }{ $line_break }如果 "{ $command }" 不可用，从 Git 检出的源码构建原生 doctor：{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = 暂留的分区 { $partition }

journal.cli.doctor.holds.partition.stopped = journal 停止时，分区 { $partition } 仍在运行。下次启动时，journal 会暂留该分区，直到其进程全部退出

journal.cli.doctor.holds.record.empty = 记录文件是空的

journal.cli.doctor.holds.record.filename = 范围目录中的分区文件名无效；journal 仍把它当作一条任务记录来读

journal.cli.doctor.holds.record.invalid = 无法解析记录：{ $error }

journal.cli.doctor.holds.record.stray = 范围目录中的非记录条目

journal.cli.doctor.holds.record.unreadable = 无法读取记录：{ $error }

journal.cli.doctor.holds.remove = 移除 { $path }：它未暂留任何任务

journal.cli.doctor.holds.scope.unknown = 无法识别范围目录的格式；journal 仍会暂留其中记录的任务

journal.cli.doctor.holds.scope.unreadable = 无法列出范围目录：{ $error }

journal.cli.doctor.holds.stray = 任务队列的进行中路径中有多余的非目录条目

journal.cli.doctor.holds.unreadable = 无法列出进行中的暂留目录：{ $error }

journal.cli.doctor.index.fix.checking = 搜索正在自行检查，如果确认损坏就会重新构建；运行 { $command } 以查看详细信息

journal.cli.doctor.index.fix.deletions = 搜索会持续重试这些删除；运行 { $command } 以查看详细信息

journal.cli.doctor.index.fix.errors = 运行 { $command } 并检查它的错误

journal.cli.doctor.index.fix.failed.files = 搜索会在每日检查时重试这些更新；运行 { $command } 以查看详细信息

journal.cli.doctor.index.fix.failed.work = 搜索每小时重试这项工作；运行 { $command } 以查看详细信息

journal.cli.doctor.index.fix.full = 运行 { $command }

journal.cli.doctor.index.fix.rebuild = 一旦确认损坏，搜索会根据你的 journal 重新构建索引；如果问题持续，运行 { $command }

journal.cli.doctor.index.fix.reset = 运行 { $command }

journal.cli.doctor.index.fix.upgrade = 更新 { $brand } 到最新版本

journal.cli.doctor.index.fix.warnings = 运行 { $command } 并检查它的警告

journal.cli.doctor.journal.absent = 没有本机 journal

journal.cli.doctor.journal.caught.up.backlog.unavailable = 无法完全确定；待处理队列读取失败：{ $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = 无法完全确定；读取 chronicle 条目失败：{ $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = 无法完全确定；读取 chronicle 失败：{ $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = 无法完全确定；读取每日配置失败：{ $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = 无法确定 { $day } 的每日单元覆盖情况：{ $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = 无法完全确定；找不到每日处理的定义：{ $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = 无法完全确定；检查 { $day } 的活动分面失败：{ $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = 无法完全确定；读取分面失败：{ $error }

journal.cli.doctor.journal.caught.up.inspect = 打开状态，查看待处理的工作和可能需要确认的支出。重新处理过去某一天的数据，可让这一天排在今天之后优先处理

journal.cli.doctor.journal.caught.up.inventory.fix = 打开状态，查看等待中的工作及其下一步

journal.cli.doctor.journal.caught.up.inventory.unavailable = 整个 journal 的检查不可用：{ $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = 整个 journal 的检查还没有结果

journal.cli.doctor.journal.caught.up.outside.backlog = 不在近期待处理队列中的每日单元，日期是 { $day }

journal.cli.doctor.journal.caught.up.repair = 重新运行 { $doctor_command }；如果问题持续，查看你的 journal 的日志

journal.cli.doctor.journal.caught.up.unit.identity = 无法读取 { $day } 的每日单元文件 { $file_name }：记录身份与路径不一致

journal.cli.doctor.journal.caught.up.unit.invalid = 无法完全确定；{ $day } 的每日单元文件 { $file_name } 格式错误：{ $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = 无法完全确定；无法读取 { $day } 的每日单元文件 { $file_name }：{ $source }

journal.cli.doctor.journal.caught.up.unit.version = 无法读取 { $day } 的每日单元文件 { $file_name }：不支持记录版本 { $version }

journal.cli.doctor.journal.caught.up.units.entry.unavailable = 无法完全确定；读取 { $day } 的每日单元条目失败：{ $error }

journal.cli.doctor.journal.caught.up.units.unavailable = 无法完全确定；读取 { $day } 的每日单元目录失败：{ $error }

journal.cli.doctor.journal.dir.writable.move = 移动或移除 { $path }，然后重新运行

journal.cli.doctor.journal.dir.writable.not.directory = journal 路径存在，但不是目录：{ $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = journal 目录不存在；最近的现存上级目录不可写：{ $path }

journal.cli.doctor.journal.dir.writable.parent.writable = journal 目录不存在；父目录 { $path } 可写

journal.cli.doctor.journal.dir.writable.unwritable = journal 目录不可写：{ $path }

journal.cli.doctor.journal.dir.writable.writable = journal 目录可写：{ $path }

journal.cli.doctor.journal.sources.readable.healthy = 上一次扫描没有发现无法读取的日期

journal.cli.doctor.journal.sources.readable.inspect.folders = 检查上面列出的日期文件夹——不是日历日期的名称，就不是 journal 能处理的一天

journal.cli.doctor.journal.sources.readable.repair.files = 修复上面列出的文件，然后对每个列出且已经结束的日期运行 { $reprocess_command }

journal.cli.doctor.journal.sources.readable.reprocess = 对每个列出且已经结束的日期运行 { $reprocess_command }

journal.cli.doctor.journal.sources.readable.stats.invalid = 无法检查——这些统计无法读取

journal.cli.doctor.journal.sources.readable.stats.missing = 无法检查——没有可读取的统计

journal.cli.doctor.journal.sources.readable.stats.predates = 无法检查——这些统计早于这个版本

journal.cli.doctor.launchd.stale.plist.absent = launchd 的 plist 不存在

journal.cli.doctor.launchd.stale.plist.arguments.missing = plist 缺少 { $plist_argument }

journal.cli.doctor.launchd.stale.plist.invalid = 无法解析 plist：{ $plist_error }：{ $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = 运行 { $uninstall_command } 移除这个已过时的 plist，然后打开 journal 应用

journal.cli.doctor.launchd.stale.plist.repair.manual = 检查 { $path }，如果不确定是什么创建了它，就把它留在原处；{ $uninstall_command } 只移除符合其预期格式的常规 XML plist

journal.cli.doctor.launchd.stale.plist.target.exists = launchd plist 目标已存在（{ $path }）

journal.cli.doctor.launchd.stale.plist.target.missing = plist 指向缺失的可执行文件：{ $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } 不是文件

journal.cli.doctor.local.bin.solstone.reachable.file.missing = { $path } 缺失

journal.cli.doctor.local.bin.solstone.reachable.path.absent = { $brand } 不在 { $path_variable }

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable } { $brand } 解析为 { $resolved }，预期是 { $expected }

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $path_variable } 中找到了 { $wrapper_path }，路径为 { $path }

journal.cli.doctor.local.bin.solstone.reachable.path.repair = 将 { $bin_dir } 在 { $path_variable } 中的位置提前，或运行 { $setup_command } 更改受管理的包装脚本的指向

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } 是符号链接，指向通过 { $path_variable } 找到的 { $brand }（{ $path }）

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = 在你的 { $path_variable } 中，将 { $install_dir } 移到 { $other_dir } 前面

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = { $path_variable } 中找到了 { $brand }，路径为 { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = 重新安装 journal 以恢复 { $executable }

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = 打开一个新的终端窗口再试一次；如果 { $brand } 仍然找不到，重新安装 journal

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = 运行 { $setup_command }，安装受管理的 { $brand } 包装脚本

journal.cli.doctor.orphan.pdf.found = { $quantity ->
   *[other] { $count } 个没有可读文档转写的原始 PDF：{ $paths }
}

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = chronicle 目录不可用

journal.cli.doctor.orphan.segment.pdf.clear = 所有原始 PDF 都有可读的文档转写

journal.cli.doctor.orphan.segment.pdf.repair = 在原始 PDF 旁添加可读取的 { $transcript_file }，然后重新运行 { $doctor_command }

journal.cli.doctor.package.executable.parent = 可执行文件没有上级目录

journal.cli.doctor.package.layout = 无法从可执行文件目录定位随包提供的 talent 根目录 { $directory }{ $newline }已遍历的上级 { $ancestor }{ $newline }site-packages 候选：{ $site }{ $newline }检出候选（{ $pyproject } + { $git_dir }）：{ $checkout }{ $newline }布局共享锚点 { $bundle }，{ $layout }，{ $template }：{ $install }{ $newline }Apple 套件 { $journal_payload } 候选：{ $embedded }

journal.cli.doctor.package.missing = 安装根目录 { $root } 缺少目录 { $path }

journal.cli.doctor.package.none = 无

journal.cli.doctor.package.target = { $newline }Cargo 目标目录 { $target } 不在任何 Git 检出的源码目录中。在那里构建的二进制文件找不到载荷，因此要将 { $target_env } 设在源码目录内

journal.cli.doctor.package.unavailable = 无法从可执行文件目录定位随包提供的 talent 根目录 { $directory }

journal.cli.doctor.parakeet.coreml.configured = parakeet 检查失败：已安装的缓存路径 { $installed } 与配置中的 { $configured } 不一致

journal.cli.doctor.parakeet.coreml.digest = parakeet 检查失败：资源 { $file } 的摘要不匹配，预期为 { $expected }，实际为 { $found }

journal.cli.doctor.parakeet.coreml.failed = parakeet 检查失败：{ $error }

journal.cli.doctor.parakeet.coreml.missing = parakeet 检查失败：资源缺失：{ $file }

journal.cli.doctor.parakeet.coreml.missing.error = parakeet 检查失败：资源缺失：{ $file }：{ $error }

journal.cli.doctor.parakeet.coreml.sentinel = parakeet 检查失败：安装完成标记文件尚未就绪，路径为 { $path }

journal.cli.doctor.parakeet.coreml.size = parakeet 检查失败：资源 { $file } 的大小不匹配，预期为 { $expected }，实际为 { $found }

journal.cli.doctor.parakeet.coreml.unreadable = parakeet 检查失败：读取 { $file } 失败：{ $error }

journal.cli.doctor.parakeet.cpp.executable = { $parakeet_cpp } 检查失败：{ $path } 下的 { $name } 不可执行

journal.cli.doctor.parakeet.cpp.missing = { $parakeet_cpp } 检查失败：{ $name } 缺失，位置是 { $path }

journal.cli.doctor.parakeet.cpp.model = { $parakeet_cpp } 检查失败：模型缺失，路径是 { $path }

journal.cli.doctor.parakeet.cpp.pin = { $parakeet_cpp } 的固定版本信息缺少 { $key }

journal.cli.doctor.parakeet.cpp.platform = { $os }/{ $arch } 不支持 { $parakeet_cpp }

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = 已配置的后端不是 { $backend_name }；检查不适用

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = { $backend_name } 二进制文件无法启动

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name } 尚未就绪：用 { $provider_command } 下载语音模型；如果随包提供的辅助程序缺失，就重新安装 journal

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } 就绪（辅助程序和模型与已签名软件包一致，辅助程序可以连接）

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } 就绪（随包提供的辅助程序存在，模型已安装，辅助程序可以连接）

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = 安装提供 { $runtime_file } 的系统 { $openmp } 运行时，然后重新运行 { $doctor_command }

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = { $backend_name } 无法启动：{ $openmp } 运行时不可用（{ $runtime_file }）

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = { $backend_name } 只支持 linux 和 windows

journal.cli.doctor.parakeet.helper.missing = { $parakeet } 辅助程序无法连接：你的 journal 正在运行，但辅助程序未运行

journal.cli.doctor.parakeet.helper.offline = { $parakeet } 辅助程序无法连接：你的 journal 未在运行

journal.cli.doctor.parakeet.helper.phase = { $parakeet } 辅助程序无法连接：你的 journal 报告其状态为 { $phase }

journal.cli.doctor.parakeet.helper.phase.checking = { $parakeet } 辅助程序无法连接：你的 journal 报告其状态为正在检查

journal.cli.doctor.parakeet.helper.start = { $parakeet } 辅助程序无法连接；启动你的 journal：{ $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable =
    { $cause ->
        [absent] { $parakeet } 辅助程序无法连接：没有程序正在侦听
        [unknown] { $parakeet } 辅助程序无法连接：无法判断是否有程序正在侦听
        [runtime] { $parakeet } 辅助程序无法连接：没有任何回应
        [timeout] { $parakeet } 辅助程序无法连接：响应超时
       *[transport] { $parakeet } 辅助程序无法连接：连接已断开
    }

journal.cli.doctor.parakeet.helper.unreachable = { $parakeet } 辅助程序无法连接：{ $error }

journal.cli.doctor.parakeet.reinstall = 重新安装 journal

journal.cli.doctor.path.repair = 修复 { $path } 的所有权和权限

journal.cli.doctor.platform.unsupported = { $platform } 上不支持

journal.cli.doctor.progress.check = { $seconds } 秒：正在检查 { $name }

journal.cli.doctor.progress.hash = { $seconds } 秒：正在校验 { $member }，已处理 { $hashed } / { $total } { $megabytes }

journal.cli.doctor.search.log.finished = 无法读取上一次已完成的搜索检查：{ $error }

journal.cli.doctor.search.log.unavailable = 搜索索引状态不可用：{ $error }

journal.cli.doctor.search.log.work = 无法读取搜索工作列表：{ $error }

journal.cli.doctor.sense.dispatch.capped.reason = 自上次处理程序成功同步以来至少有 99 个 Sense 派发错误；最新原因：{ $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = 自上次处理程序成功同步以来至少有 99 个 Sense 派发错误；最新原因不可用

journal.cli.doctor.sense.dispatch.clear = 自上次处理程序成功同步后，没有 Sense 派发错误

journal.cli.doctor.sense.dispatch.count.invalid = Sense 状态不完整：没有有效的非负派发错误计数

journal.cli.doctor.sense.dispatch.count.out.of.range = Sense 状态不完整：派发错误计数超出支持的范围

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
   *[other] 自上次处理程序成功同步以来发生了 { $count } 次 Sense 派发错误；最新原因：{ $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
   *[other] 自上次处理程序成功同步以来发生了 { $count } 次 Sense 派发错误；最新原因不可用
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
   [absent] 无法确认 Sense 派发状态：没有套接字在等待连接
   [unknown] 无法确认 Sense 派发状态：无法判断是否有套接字在等待连接
   [runtime] 无法确认 Sense 派发状态：没有任何回应
   [timeout] 无法确认 Sense 派发状态：等待回应的时间过长
   *[transport] 无法确认 Sense 派发状态：连接已断开
}

journal.cli.doctor.service.absent = 没有本机 journal 服务

journal.cli.doctor.service.conflict.warning = 在更改你的 journal 前，先解决 macos 监督进程冲突警告

journal.cli.doctor.service.crash.list = 崩溃循环：{ $services }

journal.cli.doctor.service.identity.repair = 运行 { $setup_command } 以重新安装服务

journal.cli.doctor.service.identity.repair.force = 从此安装运行 { $setup_command }，刷新服务

journal.cli.doctor.service.identity.target.absent = 服务单元格式错误：{ $path } 中没有可执行目标

journal.cli.doctor.service.identity.target.current = 服务目标与当前安装一致：{ $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = 服务目标不一致：{ $raw } 解析为 { $resolved }，预期是 { $expected }

journal.cli.doctor.service.identity.windows.current = 服务目标与当前安装一致：{ $command }

journal.cli.doctor.service.identity.windows.mismatch = 服务目标不一致：{ $mismatch }

journal.cli.doctor.service.registration.unreadable = 无法读取 journal 的服务注册——{ $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
   *[other] { $name }（{ $attempts } 次重启尝试）
}

journal.cli.doctor.service.running.logs = 运行 { $logs_command }

journal.cli.doctor.service.running.pid.invalid = 探测子进程的 PID 超出进程组 ID 的取值范围

journal.cli.doctor.service.running.registration.no.reader = 没有服务注册的读取方

journal.cli.doctor.service.running.restart = 运行 { $restart_command }；如果问题持续，运行 { $logs_command }

journal.cli.doctor.service.running.running = journal 服务正在运行

journal.cli.doctor.service.running.start = 运行 { $start_command }

journal.cli.doctor.service.running.stopped = 服务已安装但没有在运行

journal.cli.doctor.service.running.unit.failed = journal 服务单元已失败

journal.cli.doctor.service.running.unreachable = { $cause ->
   [absent] 无法取得状态——没有套接字在等待连接
   [unknown] 无法取得状态——无法判断是否有套接字在等待连接
   [runtime] 无法取得状态——没有任何回应
   [timeout] 无法取得状态——等待回应的时间过长
   *[transport] 无法取得状态——连接已断开
}

journal.cli.doctor.skill.state.checkout.required = 只有从 Git 检出的源码中才能查看 router skill 的状态

journal.cli.doctor.skill.state.directories.missing = router skill 目录不可用

journal.cli.doctor.skill.state.install = 运行 { $skills_command }

journal.cli.doctor.skill.state.link.foreign = { $skill } 指向了别处，位置是 { $path }

journal.cli.doctor.skill.state.link.missing = { $skill } 缺失，位置是 { $path }

journal.cli.doctor.skill.state.link.stale = { $path } 处的 router skill 链接已过时

journal.cli.doctor.skill.state.links.ready = router skill { $brand }，journal 已安装且为最新

journal.cli.doctor.source.default = 默认

journal.cli.doctor.sources.days.more = { $days }，另有 { $more } 天

journal.cli.doctor.sources.fold.failed = { $quantity ->
   *[other] { $count } 天没有完成处理（{ $days }）
}

journal.cli.doctor.sources.statistics.refresh = 运行 { $command }；如果问题持续，查看你的 journal 的日志

journal.cli.doctor.sources.statistics.stale = 无法检查——这些统计来自 { $hours } 小时前

journal.cli.doctor.sources.unreadable = { $quantity ->
   *[other] { $count } 天无法扫描（{ $days }）
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
   *[other] { $count } 天无法扫描（{ $days }）：{ $day }：{ $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
   *[other] { $count } 天无法扫描（{ $days }）：那一天：{ $cause }
}

journal.cli.doctor.speakers.installation.app = { $speakers_name } 安装不完整（{ $detail }）。修复：重新安装 journal 应用。

journal.cli.doctor.speakers.installation.journal = { $speakers_name } 安装不完整（{ $detail }）。修复：重新安装 journal。

journal.cli.doctor.speakers.ready = { $command } 安装就绪

journal.cli.doctor.speakers.reinstall.app = 重新安装 journal 应用

journal.cli.doctor.speakers.unavailable = { $command } 安装不可用

journal.cli.doctor.status.error = ERROR

journal.cli.doctor.status.fail = 失败

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = SKIP

journal.cli.doctor.status.warn = WARN

journal.cli.doctor.storage.inspection.log = 存储隐私：{ $error }

journal.cli.doctor.storage.privacy.choice = 这台电脑上的其他账户也许能够读取你的 journal。在这块盘上无法把它的文件夹设为私有。你可以把它留在这块盘上，或移到能让文件夹保持私有的盘上。要留在这块盘上，在你的 journal 的状态页上选择该项。

journal.cli.doctor.summary = { $total_quantity ->
   *[other] doctor：{ $total } 项检查，{ $failed } 项失败，{ $warnings } { $warning_quantity ->
   *[other] 个警告

}，跳过 { $skipped } 项，{ $errors } { $error_quantity ->
   *[other] 个错误

}
}

journal.cli.doctor.supervisor.conflict.clear = 没有 macOS 监督进程冲突（原生检查：只扫描外来启动器；没有发现竞争的 KeepAlive 启动器）

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
   *[other] 移除指向 { $app_path } 的外来启动器：{ $commands }；然后重新运行 { $doctor_command }
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
   *[other] macOS 监督进程冲突：{ $count } 个外来的 { $keep_alive } 启动器指向 { $app_path }
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
   *[other] 先解决 macOS 监督进程冲突：移除指向 { $app_path } 的外来启动器：{ $commands }；然后重新运行 { $doctor_command }
}

journal.cli.doctor.supervisor.conflict.unsupported = 在 windows 上不受支持

journal.cli.doctor.sync.directory.required = 扁平目录的下级不是目录：{ $path }

journal.cli.doctor.sync.entry.changed = 观测期间条目已改变：{ $reason }

journal.cli.doctor.sync.entry.invalid = 扁平目录条目无效 { $entry }：{ $reason }

journal.cli.doctor.sync.entry.replaced = 检查期间已改变或消失

journal.cli.doctor.sync.entry.unsafe = 安装：需要处理{ $newline }你的 journal 里有一项无法安全检查。{ $newline }把详细信息中指名的项移出你的 journal 的 "{ $sync_folder }" 文件夹，然后再试一次。{ $newline }{ $newline }详细信息：{ $newline }path: { $path }{ $newline }类型：{ $entry_type }{ $newline }原因：{ $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = 安装：需要处理{ $newline }你的 journal 里有一项无法安全检查。{ $newline }把详细信息中指名的项移出你的 journal 的 "{ $sync_folder }" 文件夹，然后再试一次。{ $newline }{ $newline }详细信息：{ $newline }path: { $path }{ $newline }类型：{ $entry_type }{ $newline }原因：{ $reason }{ $newline }名称字节：{ $bytes }

journal.cli.doctor.sync.entry.vanished = 列出期间扁平目录的条目消失了：{ $path }

journal.cli.doctor.sync.file.required = 扁平目录的条目不是普通文件：{ $path }

journal.cli.doctor.sync.folder.full = 安装：需要处理{ $newline }你的 journal 里的项太多，无法安全检查。{ $newline }检查你的 journal 的 "{ $sync_folder }" 文件夹。只移走你确定不属于那里的项，直到剩下 256 个或更少，然后再试。{ $newline }{ $newline }详细信息：{ $newline }文件夹：{ $folder }{ $newline }找到的项：超过 256 个{ $newline }最多检查：256

journal.cli.doctor.sync.folder.unsafe = 安装：需要处理{ $newline }你的 journal 有一部分无法安全检查。{ $newline }检查详细信息中的路径。它必须是你的 journal 里一个你可以打开的普通文件夹，然后再试一次。{ $newline }{ $newline }详细信息：{ $newline }path: { $path }{ $newline }原因：{ $reason }

journal.cli.doctor.sync.heartbeat = 安装：需要处理{ $newline }另一次运行的近期状态上报仍然存在。{ $newline }稍等片刻，然后再试一次。

journal.cli.doctor.sync.identity.changed = 扁平目录的身份已改变：{ $path }

journal.cli.doctor.sync.io = 对 { $path } 执行 { $operation } 失败：{ $reason }

journal.cli.doctor.sync.kind.blockdevice = 块设备

journal.cli.doctor.sync.kind.characterdevice = 字符设备

journal.cli.doctor.sync.kind.directory = 目录

journal.cli.doctor.sync.kind.fifo = 命名管道

journal.cli.doctor.sync.kind.other = 其他文件系统对象

journal.cli.doctor.sync.kind.regularfile = 普通文件

journal.cli.doctor.sync.kind.socket = Unix 套接字

journal.cli.doctor.sync.kind.symlink = 符号链接

journal.cli.doctor.sync.local = 仅这台电脑（{ $host }）

journal.cli.doctor.sync.path.invalid = 扁平目录路径无效 { $path }：{ $reason }

journal.cli.doctor.sync.peer.legacy = 仅这台电脑（{ $host }）{ $newline }  上一个其他写入者：{ $writer }（旧式机器 { $prefix }…）

journal.cli.doctor.sync.peer.unknown = 仅这台电脑（{ $host }）{ $newline }  上一个其他写入者：{ $writer }（无法识别的状态上报）

journal.cli.doctor.sync.peer.writer = 仅这台电脑（{ $host }）{ $newline }  上一个其他写入者：{ $writer }（写入者 { $prefix }…，运行 ID { $run }）

journal.cli.doctor.sync.reason.disappeared = 观测期间条目消失了

journal.cli.doctor.sync.reason.nonregular = 不是普通文件（{ $kind }）

journal.cli.doctor.sync.reason.oversized = 普通文件是 { $size } 字节，上限是 { $limit }

journal.cli.doctor.sync.reason.read = 无法读取检查到的文件

journal.cli.doctor.sync.size = 扁平目录条目超出读取上限：{ $path } 的类型为 { $kind }，大小为 { $size } 字节，超过上限 { $limit }

journal.cli.doctor.sync.symlink = 扁平目录的下级是符号链接：{ $path }

journal.cli.doctor.sync.unsupported = 安装：需要处理{ $newline }此平台不提供同步重扫描能力。

journal.cli.doctor.sync.unverifiable = 安装：需要处理{ $newline }无法核实启动状态。{ $newline }稍等片刻，然后再试一次。

journal.cli.doctor.sync.waiting = 安装：等待中{ $newline }发现了另一次运行的近期状态上报。{ $newline }{ $brand } 应用正在等待，同时检查该活动是否还在继续。它很快会再检查一次。

journal.cli.doctor.task.pace.about.cap = 有一个任务运行时间过长；超过上限后会自动停止——除非持续如此，否则无需处理

journal.cli.doctor.task.pace.healthy = 任务节奏正常

journal.cli.doctor.task.pace.status.unavailable = 监督进程状态不可用

journal.cli.doctor.task.queue.holds.absent = 没有进行中或暂留的任务分区记录

journal.cli.doctor.task.queue.holds.clear = 所有任务分区记录均正常

journal.cli.doctor.tasks.duration = { $task }（已运行 { $seconds } 秒，上限 { $limit } 秒）

journal.cli.doctor.tasks.long = 运行时间过长：{ $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
   *[other] { $count } 段 journal 不会自行重试的录音（{ $handler_key }：{ $handler }，{ $reason_key }：{ $reason_code }）：{ $identities }
}

journal.cli.doctor.unretryable.transcribe.input.clear = journal 不会自行重试的录音有 0 段（处理程序：{ $handler }，{ $reason_key }：{ $reason_code }）

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = 读取 chronicle 的日期失败：{ $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = 无法读取段目录 { $path }：{ $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = 无法读取 { $path } 中的段条目：{ $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = { $path } 中的处理记录缺少处理程序字段

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = { $path } 中的段身份无效：{ $error }

journal.cli.doctor.unretryable.transcribe.input.open = 无法打开 { $path }：{ $error }

journal.cli.doctor.unretryable.transcribe.input.read = 无法读取 { $path }：{ $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = { $path } 的第一行 不是有效的 utf-8：{ $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = { $path } 的第一行 不是有效的 json：{ $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = { $path } 的第一行 超出字节上限

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = { $path } 的第一行 无法确定，或超出字节上限

journal.cli.doctor.unretryable.transcribe.input.scan.failed = 无法确定有多少段录音是 journal 不会自行重试的（{ $reason }）

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = 无法列出 { $day } 的段：{ $error }

journal.cli.doctor.usage.argument = usage: { $syntax }{ $line_break }{ $command }: error: 意外的参数

journal.cli.doctor.usage.formats = usage: { $syntax }{ $line_break }{ $command }: error: { $json_flag } 和 { $jsonl_flag } 互斥

journal.cli.doctor.usage.port = usage: { $syntax }{ $line_break }{ $command }: error: { $port_flag } 需要一个整数

journal.cli.doctor.vad.contract = { $vad } 辅助程序已运行，但没有报告 closed-stdin 用法约定（退出码 { $exit_code }）：{ $stderr }

journal.cli.doctor.vad.executable = 无法为 { $vad } 辅助进程确定当前可执行文件：{ $error }

journal.cli.doctor.vad.layout = { $vad } 辅助程序查找超出了正在运行的已签名应用载荷

journal.cli.doctor.vad.loader = { $vad } 辅助程序无法加载 { $library }

journal.cli.doctor.vad.missing = { $vad } 缺少辅助程序二进制文件：{ $path }

journal.cli.doctor.vad.parent = 找不到当前可执行文件的父目录，无法查找 { $vad } 辅助程序

journal.cli.doctor.vad.probe.log = { $vad } 辅助程序探测失败：{ $error }

journal.cli.doctor.vad.ready = { $vad } 辅助程序可以启动（closed-stdin 用法约定）

journal.cli.doctor.vad.repair.install = 重新安装 journal，然后重新运行 { $doctor_command }

journal.cli.doctor.vad.repair.install.app = 重新安装 journal 应用，然后重新运行 { $doctor_command }

journal.cli.doctor.vad.repair.restart = 重启 journal，然后重新运行 { $doctor_command }；如果仍然超时，重新安装 journal

journal.cli.doctor.vad.repair.restart.app = 重启 journal 应用，然后重新运行 { $doctor_command }；如果仍然超时，重新安装 journal 应用

journal.cli.doctor.vad.spawn = { $vad } 无法执行辅助程序：{ $cause }

journal.cli.doctor.vad.timeout = { $vad } 辅助程序未在 { $timeout } 内退出

journal.cli.doctor.vad.unresolved = 无法解析 { $vad } 辅助程序路径：{ $cause }

journal.cli.doctor.windows.onnx.helper = { $onnx } 辅助程序不是已签名应用载荷中声明的成员

journal.cli.doctor.windows.onnx.member = 已签名 { $onnx } 应用载荷拒绝 { $member }：{ $error }

journal.cli.doctor.windows.onnx.platform = { $windows } { $onnx } 软件包校验需要 { $windows } 运行时

journal.cli.doctor.windows.onnx.verification = 无法校验已签名的 { $onnx } 应用载荷：{ $error }

journal.cli.doctor.windows.parakeet.executable = 无法确定正在运行的 journal 可执行文件：{ $error }

journal.cli.doctor.windows.parakeet.layout = 正在运行的 journal 可执行文件不在软件包的 bin 目录中：{ $path }

journal.cli.doctor.windows.parakeet.member = 已签名 { $parakeet_name } 应用载荷拒绝 { $member }：{ $error }

journal.cli.doctor.windows.parakeet.parent = 正在运行的 journal 可执行文件没有所在目录：{ $path }

journal.cli.doctor.windows.parakeet.platform = Windows { $parakeet_name } 软件包校验需要 Windows 运行时

journal.cli.doctor.windows.parakeet.root = 软件包的 bin 目录没有软件包根目录：{ $path }

journal.cli.doctor.windows.parakeet.verification = 无法校验已签名的 { $parakeet_name } 应用载荷：{ $error }

journal.cli.host.arguments.invalid = { $command }: error: 无效参数

journal.cli.host.backfill.facet.ids.help = usage: { $syntax }{ $line_break }{ $line_break }回填所有分面声明中缺失的 { $term } 标识符。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }把回填的分面 ID 写到磁盘（默认为试运行）{ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: error: { $error }

journal.cli.host.backfill.facet.ids.usage = usage: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
   *[other] { $backfilled_quantity ->
   *[other] 已检查 { $scanned } 个分面；已为 { $backfilled } 个分面回填 ID。

}

}

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
   *[other] { $backfilled_quantity ->
   *[other] 试运行：已检查 { $scanned } 个分面；{ $backfilled } 个分面需要 ID（传入 { $literal_commit } 来应用）。

}

}

journal.cli.host.check.help = usage: { $syntax }{ $line_break }{ $line_break }随包提供的 journal 本地模型的就绪结论。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }把就绪结论输出为 { $term } 给智能体{ $line_break }

journal.cli.host.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: 身份准入被拒绝：{ $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: 身份所属账户检查未通过：{ $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: 身份根目录检查未通过：{ $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: journal 路径被拒绝：{ $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = 无法读取 { $path } 处的设置文件。你的设置没有更改。修复该文件，或从备份恢复 { $literal_1 }，然后重试。

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: 拒绝跨文件系统移动（文件系统 ID：{ $source_device } 和 { $target_device }）。用 "{ $literal_1 }" 停止你的 journal，把 journal 文件夹复制到新路径，使用 { $literal_3 }，再用 "{ $literal_2 }" 启动你的 journal

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: 拒绝操作：{ $literal_3 } 要求目标未在使用；当前位置：{ $current_state }，目标：{ $target_state }；有效旗标：{ $literal_1 }，{ $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: journal 已设置为 { $path }

journal.cli.host.config.execute.before.mutation = solstone journal config: 更改前拒绝操作：{ $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: 警告：{ $literal_1 } 跳过确认和目标活动检查

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: 被拒绝：移动目标已存在：{ $path }

journal.cli.host.config.help = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }显示已配置的 journal 路径和来源{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }更改此安装使用的 journal 路径{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: 被拒绝：journal 路径包含对 shell 有意义的字符：{ $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: 被拒绝：{ $path } 是源码树的后备路径，但这里不是源码检出

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = 无法在原来的 journal 文件夹重启服务

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: 被拒绝：移动源不存在：{ $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: 被拒绝：移动目标的父目录不存在：{ $directory }

journal.cli.host.config.plan.action.action = 动作：{ $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = 当前 journal 保持原样。以后要重新采纳它：{ $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = 当前：{ $path }（{ $state }）

journal.cli.host.config.plan.dry.run.yes.nothing.will = 试运行：是；不会做任何更改

journal.cli.host.config.plan.filesystem.different.devices = 文件系统：不同的设备

journal.cli.host.config.plan.filesystem.same.device = 文件系统：同一设备

journal.cli.host.config.plan.move = 移动

journal.cli.host.config.plan.plan.summary = { $literal_1 } - 计划摘要

journal.cli.host.config.plan.proceed = 继续

journal.cli.host.config.plan.re.run.with.yes.proceed = 重新运行，并加上 { $literal_1 } 以继续

journal.cli.host.config.plan.switch = 切换

journal.cli.host.config.plan.target.path.state = 目标：{ $path }（{ $state }）

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = 已保存的 journal 位置无法识别或无法读取；设置没有更改

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = 无法读取你的设置；设置没有更改：{ $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = journal 文件夹迁移需要一个受管理的 { $literal_1 } 安装

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: 被拒绝：无法读取 { $path }：{ $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = 此命令等待期间 journal 位置已改变；再次尝试更改文件夹

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: 拒绝操作：当前位置：{ $current_state }，目标：{ $target_state }；有效旗标：{ $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = journal 路径不是 { $literal_1 }

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: 移动之前无法停止服务（{ $error }）

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: 移动之前无法停止服务

journal.cli.host.config.run.move.move.failed.e = solstone journal config: 移动失败：{ $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = journal 已移动；包装脚本已更新；服务已重启。

journal.cli.host.config.run.move.remains.at.target.could.not = journal 仍位于 { $target }；未能完成新位置的保存：{ $e }；重试：{ $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = journal 仍位于 { $target }；重试：{ $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = 服务已安装但没有在运行；journal 已移动；包装脚本已更新。

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = 服务未安装；journal 已移动；包装脚本已更新。

journal.cli.host.config.run.move.wrapper.updated.target.but.service = 包装脚本已更新为 { $target } 但服务启动失败；手动重启

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: 被拒绝：无法创建 { $path }：{ $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: 被拒绝：无法查看受管理的包装脚本：{ $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: 被拒绝：无法锁定受管理的包装脚本：{ $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = 未能完成新 journal 位置的保存：{ $message }；重试：{ $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = 未能完成新 journal 位置的保存：{ $e }；重试：{ $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = 在更改 journal 文件夹之前无法停止服务

journal.cli.host.config.run.switch.now.at.target.could.not = 你的 journal 现在位于 { $target }；无法更新它的服务：{ $error }；重试：{ $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = 服务已安装但没有在运行；包装脚本已更新。

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = 服务未安装；包装脚本已更新。

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: 包装脚本已改为指向 { $target }，但未能重启 journal 服务（{ $error }）。手动重启

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: 包装脚本已改为指向 { $target }，但 "{ $literal_1 }" 退出，退出码为 { $code }。排查后手动重启

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = 包装脚本已更新；服务已重启。

journal.cli.host.config.run.unsupported.folder.service.action = 不支持的 journal 文件夹服务动作

journal.cli.host.config.service.summary.service.installed.and.running.will = 服务：已安装且正在运行；将停止、移动、改写包装脚本并重启

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = 服务：已安装且正在运行；将改写包装脚本并重启

journal.cli.host.config.service.summary.service.installed.but.not.running = 服务：已安装但没有在运行；将移动并改写包装脚本

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = 服务：已安装但没有在运行；将改写包装脚本

journal.cli.host.config.service.summary.service.not.installed.will.move = 服务：未安装；将移动并改写包装脚本

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = 服务：未安装；将改写包装脚本

journal.cli.host.config.show.next.next = 下一个：{ $next }

journal.cli.host.config.show.source.built.in.default = 内置默认值（{ $literal_1 }）

journal.cli.host.config.show.source.source.tree.fallback = 源码树后备

journal.cli.host.config.show.source.user.toml = 用户配置（{ $literal_1 }）

journal.cli.host.config.state.active = 使用中

journal.cli.host.config.state.not.active = 非活动

journal.cli.host.config.usage = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = 先移开 { $path }，然后运行 "{ $literal_1 }"

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: 拒绝操作：{ $wrapper } 不是受管理的包装程序（先运行 "{ $literal_1 }" 安装包装程序）

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = 接口约定：浏览器模式的字节内容与 { $literal_1 } 不一致

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = 接口约定：无法读取浏览器 模式 { $path }：{ $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = 接口约定：无效 { $literal_1 } 模式 { $path }：{ $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = 接口约定：缺少必需的 模式 来源：{ $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = 接口约定：{ $path }：journal 接口约定格式 id 重复 '{ $format_id }'

journal.cli.host.contract.build.bundle.path.format.id.must.be = 接口约定：{ $path }：{ $literal_1 } 必须是字符串

journal.cli.host.contract.build.bundle.schema.must.be.json.object = 接口约定：模式 必须是 { $literal_1 } 对象：{ $path }

journal.cli.host.contract.build.help = usage: { $syntax }{ $line_break }{ $line_break }构建 journal 接口约定套件。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }检查套件是否为最新，且不写入。{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }接口约定的源码检出，或已安装软件包的根目录。{ $line_break }

journal.cli.host.contract.build.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = usage: { $syntax }{ $line_break }{ $line_break }按各自的 模式 检查套件和 journal 文件。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }要额外验证的 journal 根目录（可重复）。{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }接口约定的源码检出，或已安装软件包的根目录。{ $line_break }

journal.cli.host.contract.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = solstone journal 接口约定套件格式错误

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }：已移除的格式

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }：已移除的键字段 '{ $field }'

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }：已移除的生产者路径 '{ $path }'

journal.cli.host.contract.discover.schema.sources.path.missing.meta = 接口约定：{ $path }：缺失 { $contract_meta }

journal.cli.host.contract.fixture.journal.fixture.missing.path = 接口约定：缺少测试用的 journal：{ $path }

journal.cli.host.contract.format.errors.invalid.json.schema = 无效 { $literal_1 } 模式：{ $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = 接口约定：找不到 solstone 软件包目录树：{ $path }

journal.cli.host.contract.help = usage: { $syntax }{ $line_break }{ $line_break }构建并验证 journal 接口约定套件。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }构建接口约定套件。{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }检查套件和 journal 文件。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = 接口约定：无效 { $literal_1 } 在 { $path }：{ $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = 接口约定：{ $path }：{ $literal_1 } 必须是列表

journal.cli.host.contract.metadata.path.key.fields.must.be = 接口约定：{ $path }：{ $literal_1 } 必须是列表

journal.cli.host.contract.metadata.path.missing.metadata.key = 接口约定：{ $path }：缺少接口约定元数据：{ $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = 接口约定：无法查看当前可执行文件：{ $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = 接口约定：无法从 { $path } 定位已安装的 solstone 软件包或 Git 检出的源码目录

journal.cli.host.contract.run.build.cannot.create.bundle.directory = 接口约定：无法创建套件目录：{ $error }

journal.cli.host.contract.run.build.cannot.write.path = 接口约定：无法写入 { $path }：{ $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } 已过时；运行 "{ $literal_1 }"

journal.cli.host.contract.run.build.wrote.path = 已写入 { $path }

journal.cli.host.contract.run.check.bundle.artifact.missing.path = 接口约定：缺少套件产物：{ $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = 接口约定：在 { $path } 下找不到接口约定涵盖的文件

journal.cli.host.contract.run.check.tree.not.found.path.expected = 接口约定：找不到 journal 目录树：{ $path }（预期是 { $expected }）

journal.cli.host.contract.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = 不受支持的接口约定文件种类：{ $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } 需要一行标头

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = 无效 { $literal_1 }：{ $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = 行必须是 { $literal_1 } 对象

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = 缺少 模式 定义

journal.cli.host.contract.validate.json.invalid.json = 无效 { $literal_1 }：{ $error }

journal.cli.host.contract.validated = { $quantity ->
   *[other] 已验证 { $root } 下 { $display_count } 个接口约定涵盖的文件

}

journal.cli.host.contract.walk.four.levels.cannot.read.entry = 接口约定：无法读取 journal 条目：{ $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = 接口约定：无法读取 { $path }：{ $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = 接口约定：无法读取 模式 条目：{ $error }

journal.cli.host.convey.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } Web 界面{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }服务端口{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }启用调试日志{ $line_break }

journal.cli.host.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.cortex.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } { $term_4 } talent 管理器{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }启用调试日志{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = cortex 服务失败：{ $error }

journal.cli.host.cortex.usage = usage: { $syntax }{ $line_break }

journal.cli.host.down.help = usage: { $syntax }{ $line_break }{ $line_break }停止 journal 服务。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.facet.candidates.help = usage: { $syntax }{ $line_break }{ $line_break }记下反复出现的分面检查候选。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }启用调试日志{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
   *[other] 已保存/已更新 { $display_count } 个分面候选。

}

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: error: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: error: journal 根目录 { $path } 不是目录

journal.cli.host.facet.candidates.usage = usage: { $syntax }{ $line_break }

journal.cli.host.grab.help = usage: { $syntax }{ $line_break }{ $line_break }遍历已有的屏幕帧，并可选地写出帧图像。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }路径 token：{ $path_tokens }{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }把所选帧图像写到这里（{ $extension }，{ $extension_12 }，{ $extension_13 }，或{ $line_break }{ $spaces_17 }{ $extension_15 }）。{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }替换已有的输出路径。{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }输出 { $term } 而不是表格或纯文本输出。{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }启用调试日志{ $line_break }

journal.cli.host.grab.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
   *[other] Callosum：{ $clients } 个客户端

}

journal.cli.host.health.ced.ready = ced.cpp 声音标签引擎和模型已就绪

journal.cli.host.health.ced.unsupported = ced 安装：不受支持的平台 { $os }/{ $arch }；跳过 ced 声音标签资源

journal.cli.host.health.crash.attempts = { $quantity ->
   *[other] { $space_2 }{ $name } { $attempts } 次重启尝试

}

journal.cli.host.health.crash.reason = { $quantity ->
   *[other] { $space_2 }{ $name } { $attempts } 次重启尝试{ $space_2 }{ $reason }

}

journal.cli.host.health.crashed = { $line_break }已崩溃：{ $line_break }

journal.cli.host.health.heartbeat.ok = 状态上报：正常{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }状态上报：已过时（{ $stale }）

journal.cli.host.health.held = { $space_2 }暂留 { $partition } { $reason }

journal.cli.host.health.help = usage: { $syntax }{ $line_break }{ $line_break }显示保留的监督服务状态。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }启用调试输出{ $line_break }

journal.cli.host.health.logs.help = usage: { $syntax }{ $line_break }{ $line_break }查看运行服务日志。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }要显示的行数（默认：5）{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }跟随日志输出{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }显示从 { $argument } 起的行{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }显示一个服务的行{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }显示匹配 { $argument_16 } 的行{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }启用调试输出{ $line_break }

journal.cli.host.health.logs.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = 媒体处理器：没有报告

journal.cli.host.health.media.depth.stale = 媒体处理器：{ $depth } 项待处理（状态已过时，距上次上报 { $seconds } 秒）

journal.cli.host.health.media.idle = 媒体处理器：空闲

journal.cli.host.health.media.pending = 媒体处理器：{ $depth } 待处理

journal.cli.host.health.media.stale = 媒体处理器：状态已过时（距上次上报 { $seconds } 秒）

journal.cli.host.health.not.running = 无法连接：你的 journal 没有在运行{ $line_break }

journal.cli.host.health.queue = { $space_2 }已排队 { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }队列暂留 { $reason } { $details }

journal.cli.host.health.rfdetr.assets = 物体检测已降级，因为其 RF-DETR 资源不可用。屏幕描述会继续。使用 "{ $command }" 来检查或修复 RF-DETR 资源。

journal.cli.host.health.rfdetr.package = 物体检测不可用。修复或重新安装你的 journal。

journal.cli.host.health.rfdetr.ready = rf-detr.cpp 物体检测引擎和模型已就绪

journal.cli.host.health.rfdetr.unsupported = rf-detr 安装：不受支持的平台 { $os }/{ $arch }；跳过 rf-detr 物体检测资源

journal.cli.host.health.runtime = 无法连接：运行状况运行时不可用：{ $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }运行时长 { $days } 天

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }运行时长 { $days } 天 { $hours } 小时

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }运行时长 { $days } 天 { $hours } 小时 { $minutes } 分钟

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }运行时长 { $days } 天 { $minutes } 分钟

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }运行时长 { $hours } 小时

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }运行时长 { $hours } 小时 { $minutes } 分钟

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }运行时长 { $minutes } 分钟

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }运行时长 { $seconds } 秒

journal.cli.host.health.services = 服务：{ $line_break }

journal.cli.host.health.socket.encoding = 无法连接：callosum 套接字路径不是有效的 UTF-8{ $line_break }

journal.cli.host.health.socket.inspect = 无法连接：callosum 套接字无法查看：{ $reason }{ $line_break }

journal.cli.host.health.socket.missing = 无法连接：找不到 callosum 套接字，路径是 { $path }{ $line_break }

journal.cli.host.health.socket.type = 路径不是 Unix 套接字

journal.cli.host.health.status.error = 无法连接：监督进程状态错误：{ $service }：{ $reason }{ $line_break }

journal.cli.host.health.status.invalid = 无法连接：监督进程在 { $path } 处提供的状态载荷无效

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration } 秒

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration } 秒{ $space_2 }过慢（上限 { $limit } 秒）

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration } 秒{ $space_2 }卡住（上限 { $limit } 秒）

journal.cli.host.health.tasks = 任务：{ $line_break }

journal.cli.host.health.tasks.empty = 任务：无{ $line_break }

journal.cli.host.health.timeout = 等待监督进程状态超时（10 秒）{ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
   *[other] 等待监督进程状态超时（10 秒；已丢弃 { $count } 个格式错误的帧）{ $line_break }
}

journal.cli.host.health.usage = usage: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = usage: { $syntax }{ $line_break }{ $line_break }运行一次确定性的运行状况修复{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }无论最近是否查过，都做完整检查{ $line_break }

journal.cli.host.heartbeat.oplog = 创建状态上报 oplog 失败：{ $detail }

journal.cli.host.heartbeat.usage = usage: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = 托管的 { $service } 服务准入被拒绝：{ $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = 无法显示导入日期提示：{ $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = 无法显示导入大小：{ $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = parakeet 资源：正在从 { $literal_2 } 下载 { $model } { $literal_4 } 模型（{ $literal_3 }）。见 { $literal_1 }。

journal.cli.host.install.models.help = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }安装并校验 { $term } 随包的 { $argument } 模型（本机 { $argument_8 } 产物和随包的{ $line_break }{ $term_9 }{ $path } 资源）。默认检查本机 { $argument_8 } 产物，{ $line_break }缺失时获取；{ $flag } 会重新获取；{ $flag_12 } 只校验，{ $line_break }有任何问题时以非零退出码退出。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }仅校验随包资源和本机 { $argument_8 } 产物，{ $line_break }{ $spaces_24 }不获取产物。{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }忽略就绪状态，重新获取{ $path_20 } 本机 { $argument_8 }{ $line_break }{ $spaces_24 }产物。{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }只安装或校验 journal 就绪检查所需的随包模型，{ $line_break }{ $spaces_24 }不获取可选提供商。{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }要安装或校验的 journal 版本。{ $literal } 在{ $line_break }{ $spaces_24 }{ $literal_27 }{ $path_28 } 上采用 { $argument_26 }，然后由 { $literal } 检测。{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = { $literal_1 } 安装：不受支持的平台 { $os }/{ $arch }；跳过 { $literal_1 } 物体检测资源

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = parakeet 模型 { $model_name }：{ $percent }%（{ $received } / { $total } MB）

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = parakeet 模型 { $model_name }：正在校验下载

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = parakeet 设置：开始下载

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = parakeet 设置：正在下载所需文件 { $percent }%（{ $received } / { $total } MB）

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = 正在准备 parakeet 语音模型：{ $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = { $literal_1 } 检查失败：模型缺失，路径是 { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = { $literal_1 } 检查失败：{ $name } 缺失，位置是 { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = { $literal_1 } 检查失败：{ $path } 下的 { $name } 不可执行

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = 缺少 parakeet 模型路径

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = 缺少 parakeet 路径

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = parakeet 安装：不受支持的平台 { $os }/{ $arch }；受支持的是：{ $literal_1 }，{ $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet：语音识别在 windows 上随 journal 应用提供，因此没有要下载的内容

journal.cli.host.install.models.ready.line.model.ready.path = 模型就绪：{ $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = 无效的 { $literal_1 }={ $literal_2 }；在 { $os }/{ $arch } 上使用 { $literal_3 }

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = 无效 { $literal_1 }='{ $value }'；使用 { $literal_3 } 或 { $literal_2 }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = { $os } 不支持变体 { $literal_1 }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = { $os }/{ $arch } 不支持变体 { $literal_1 }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = { $os } 不支持变体 { $literal_1 }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = { $os }/{ $arch } 不支持变体 { $literal_1 }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = { $os } 不支持变体 { $literal_1 }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = { $os }/{ $arch } 不支持变体 { $literal_1 }

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = rf-detr 资源：正在校验随包的 { $literal_2 } { $version } 引擎（{ $literal_3 }）和 { $literal_4 } nano { $literal_5 } 权重（{ $literal_3 }）。见 { $literal_1 }。

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = 物体检测不可用。修复或重新安装你的 journal。{ $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = 语音安装已在进行；等待它完成

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = 随包资源校验失败：{ $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = 正在观察 parakeet 安装：{ $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = 已在为另一个目标安装 parakeet

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = parakeet 安装失败

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = 观察 parakeet 安装时超时

journal.cli.host.install.models.usage = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = { $provider } 安装失败

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = 本地模型资源：正在从 { $literal_2 } 下载 { $literal_4 } 运行时（{ $literal_7 }；{ $literal_6 } 版本还含有采用 { $literal_5 } 许可的运行时组件）和模型（{ $literal_3 }）。见 { $literal_1 }。

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = 本地思考会在需要时从 { $literal_2 } 下载模型和视觉投影器（{ $literal_3 }）。运行时随 journal 提供。见 { $literal_1 }。

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = 本地思考会从 { $literal_2 } 下载模型（{ $literal_3 }）。{ $literal_4 } 运行时随 journal 提供。见 { $literal_1 }。

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = { $literal_2 } 及其语音模型在 windows 上随 journal 提供，因此没有要安装的内容。见 { $literal_1 }。

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 } 无法在 mac 上运行。mac 改用其 { $literal_2 } 模型进行转写。

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 } 随 journal 提供。在它能运行之前，你的 journal 会从 { $literal_2 } 获取语音模型（{ $literal_4 }）并存入这个 journal 的提供商缓存。见 { $literal_1 }。

journal.cli.host.install.provider.help = usage: { $syntax }{ $line_break }{ $line_break }安装或重试一个提供商运行时。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }要安装的提供商：'{ $literal }' 或 '{ $literal_7 }'。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = 本地指纹派发省略了 target_fingerprint_sha256

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = 已在为另一个目标安装 { $provider }

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = 观察 { $provider } 安装时超时

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = 正在观察 { $provider } 安装：{ $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = parakeet 已安装

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = 不受支持的提供商 { $provider }；受支持的是：{ $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = 本地组件已安装

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = 无法读取已持久化的 { $provider } 安装状态：{ $error }

journal.cli.host.install.provider.usage = usage: { $syntax }{ $line_break }

journal.cli.host.installation.executable = 无法解析当前可执行文件：{ $error }

journal.cli.host.installation.executable.parent = 当前可执行文件没有所在目录

journal.cli.host.installation.recovery = 无法核实此安装。{ $line_break }运行 "{ $setup }" 进行检查。如果设置成功完成，再试一次。{ $line_break }详细信息：{ $detail }

journal.cli.host.installation.root = 无法从 { $directory } 解析安装身份根目录

journal.cli.host.logs.count = 计数无效：{ $detail }

journal.cli.host.logs.follow.descriptor = 无法为 { $path } 建立目录清单：跟随日志期间 oplog 描述符已改变

journal.cli.host.logs.follow.empty = 没有找到日志文件。

journal.cli.host.logs.follow.failed = 对 { $path } 执行 { $operation } 失败

journal.cli.host.logs.follow.root = 无法为 { $path } 建立目录清单：journal 根目录不可用

journal.cli.host.logs.follow.source = 对 { $path } 执行 { $operation } 失败：{ $source }

journal.cli.host.logs.grep.compile = 无法编译正则表达式

journal.cli.host.logs.grep.invalid = 正则表达式无效，字节偏移是 { $offset }

journal.cli.host.logs.grep.unsupported = 不受支持的正则特性 '{ $family }'，字节偏移 { $offset }

journal.cli.host.logs.health.error = 运行状况日志：{ $detail }

journal.cli.host.logs.health.usage = { $command }: error: { $detail }

journal.cli.host.logs.service.empty = === 服务日志 ===（没有 oplog 末级日志文件）

journal.cli.host.logs.service.error = 服务日志：{ $detail }

journal.cli.host.logs.service.heading = === 服务日志 ===

journal.cli.host.logs.service.operation = { $operation } 失败：{ $source }

journal.cli.host.logs.service.unsupported = 错误：不受支持的平台 '{ $platform }'

journal.cli.host.logs.since.invalid = 无效的时间：'{ $input }'。例如，{ $examples }

journal.cli.host.logs.since.overflow = Python 整数过大，无法转换成 C int

journal.cli.host.main.windows.service.admission.failed = windows 服务准入失败：{ $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils}:{ $path } 第 { $line } 行的 { $literal_json } 无效：{ $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity } 没有编入此构建

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: 未知结果 { $value }

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: 未知工具 { $value }

journal.cli.host.mcp.activity.bytes = { $space_4 }字节：{ $space_3 }{ $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }创建时间：{ $created }

journal.cli.host.mcp.activity.help = usage: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }显示各连接请求了什么，以及每个请求如何结束。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }仅限 bearer 令牌连接，按它的标签{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }仅一个 { $term } 连接，按客户端 ID{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }使用 { $flag }，当一个客户端 ID 有多项授权时，用它指定其中一项{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }仅限对此工具的请求{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }仅限以此方式结束的请求{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }从这一天起{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }直到并包括这一天{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }最多 N 个请求，1 到 1000（默认：20）{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }打印 { $term_25 }{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
   *[other] 在已检查的 { $examined } 条记录中没有匹配项；更早的记录中可能还有。

}

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = 没有匹配的 { $literal_mcp } 活动记录。

journal.cli.host.mcp.activity.origin = { $space_4 }来源：{ $space_2 }{ $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = 提高 { $literal_limit } 或缩小 { $literal_day_from }/{ $literal_day_to } 以查看更多。

journal.cli.host.mcp.activity.reason = { $space_4 }原因：{ $space_2 }{ $reason }

journal.cli.host.mcp.activity.record = { $space_4 }记录：{ $space_2 }{ $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }请求：{ $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }请求：（参数超出记录上限，没有保存）

journal.cli.host.mcp.activity.request.legacy = { $space_4 }请求：（模式 1：没有记录）

journal.cli.host.mcp.activity.result = { $count_quantity ->
   *[other] { $space_4 }结果：{ $space_2 }{ $count } 个结果，摘要 { $digest }

}

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
   *[other] { $space_4 }结果：{ $space_2 }{ $count } 个结果，摘要 { $digest }，目标是 { $targets }

}

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
   *[other] { $space_4 }结果：{ $space_2 }{ $count } 个结果，摘要 { $digest }，目标是 { $targets }，…

}

journal.cli.host.mcp.activity.schema.connection = （模式 1：没有记录到连接）

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
   *[other] 已检查 { $examined } 条记录，显示其中 { $shown } 条。{ $counts }

}

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
   *[other] 已检查 { $examined } 条记录，显示其中 { $shown } 条（更早可能还有）。{ $counts }

}

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
   *[other] 范围内有 { $count } 条记录无法解析，没有计入上面的数字。

}

journal.cli.host.mcp.connect.clients.footer = 出现提示时，在浏览器里输入配对码并选择权限。

journal.cli.host.mcp.connect.clients.heading = 连接这台电脑上的编程智能体：

journal.cli.host.mcp.connect.help = usage: { $syntax }{ $line_break }{ $line_break }显示如何连接本机编程智能体，并检查本机 { $term } 就绪情况。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }输出机器可读的 { $json_term }{ $line_break }

journal.cli.host.mcp.connect.local.config.error = 本机 { $term }：{ $url }（无法读取 journal 配置）

journal.cli.host.mcp.connect.local.disabled = 本机 { $term }：{ $url }（已在智能体视图中关闭）

journal.cli.host.mcp.connect.local.listening = 本机 { $term }：{ $url }（正在接受连接）

journal.cli.host.mcp.connect.local.not.running = 本机 { $term }：{ $url }（未运行。用 { $up_cmd } 启动你的 journal，或打开 journal 应用。）

journal.cli.host.mcp.connect.local.port.in.use = 本机 { $term }：{ $url }（端口 { $port } 已被其他程序占用）

journal.cli.host.mcp.connect.local.unreachable = 本机 { $term }：{ $url }（报告为正在运行，但没有响应）

journal.cli.host.mcp.connect.not.compiled = { $cmd } 没有编入此构建

journal.cli.host.mcp.connect.pairing.closed = 可配对的时间：已关闭。打开你的 journal 的智能体视图获取配对码：

journal.cli.host.mcp.connect.pairing.locked = 可配对的时间：尝试次数过多，已锁定。打开你的 journal 的智能体视图获取新配对码：

journal.cli.host.mcp.connect.pairing.open = 可配对的时间：已开启（{ $expires_at } 过期）

journal.cli.host.mcp.connect.pairing.other.door = 可配对的时间：当前配对码用于其他连接途径。打开你的 journal 的智能体视图获取本机配对码：

journal.cli.host.mcp.connect.pairing.unavailable = 可配对的时间：不可用（无法读取 { $oauth_term } 存储）

journal.cli.host.mcp.connect.remote.heading = 其他活动的 { $term } 连接途径：

journal.cli.host.mcp.connect.uninitialized = 你的 journal 还没有在这台电脑上设置。先运行 { $setup_cmd }。

journal.cli.host.mcp.help = usage: { $syntax }{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $line_break }子命令：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }运行 { $term } 端点{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }为这台电脑上的智能体运行此连接{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }显示 { $term } 端点状态{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }管理 { $term } bearer 令牌{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }管理智能体配对码{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }管理已注册的 { $term_16 } 客户端{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }管理连接的权限{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }显示各连接请求了什么，以及每个请求如何结束{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }不打开端口，发起一次 { $term } 读取{ $line_break }

journal.cli.host.mcp.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $line_break }子命令：{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }显示如何连接本机编程智能体，并检查本机 { $term } 就绪情况{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }运行 { $term } 端点{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }为这台电脑上的智能体运行此连接{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }显示 { $term } 端点状态{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }管理 { $term } bearer 令牌{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }管理智能体配对码{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }管理已注册的 { $term_16 } 客户端{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }管理连接的权限{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }显示各连接请求了什么，以及每个请求如何结束{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }不打开端口，发起一次 { $term } 读取{ $line_break }

journal.cli.host.mcp.local.door.help = usage: { $syntax }{ $line_break }{ $line_break }为这台电脑上的智能体运行此连接。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door } 没有编入此构建

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcp local-door 失败：{ $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = usage: { $syntax }{ $line_break }{ $line_break }管理已注册的 { $term } 客户端。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }{ $line_break }子命令：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }列出已注册的 { $term } 客户端{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }撤销一个已注册的 { $term } 客户端{ $line_break }

journal.cli.host.mcp.oauth.list.help = usage: { $syntax }{ $line_break }{ $line_break }列出已注册的 { $term } 客户端。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth } 没有编入此构建

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: 没有这样的 { $literal_oauth } 客户端

journal.cli.host.mcp.oauth.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }撤销一个已注册的 { $term } 客户端。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }要撤销的客户端{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = 已撤销 { $literal_oauth } 客户端 { $client_id }。

journal.cli.host.mcp.pairing.at.expires.at = 过期时间 { $expires_at }。

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = 它只在你自己的域名上有效。

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = 它只对这台电脑上的智能体有效。

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = 此配对码仅对这台电脑上的智能体有效。要用其他方式连接智能体，使用 `{ $literal_door } lan`，或将 lan 换成 { $literal_solstone_me } 或 hostname。

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = 此配对码仅对你的网络内的智能体有效。

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = 此配对码只能通过 { $literal_solstone_me } 使用。

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: 此 journal 还未设置主机名。先在智能体视图中设置主机名。

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: 无法读取此 journal 的配置。

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: 没有可撤销的活动配对码

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = 已撤销活动的配对码。

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = 立即保存。它不会再次显示，也无法恢复：

journal.cli.host.mcp.pairing.generate.help = usage: { $syntax }{ $line_break }{ $line_break }为智能体生成配对码，10 分钟内有效，且只能使用一次。它只显示一次。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }配对码的适用范围（默认：{ $literal }，这台电脑上的智能体）{ $line_break }

journal.cli.host.mcp.pairing.generated = 已生成配对码，10 分钟内有效，且只能使用一次。

journal.cli.host.mcp.pairing.help = usage: { $syntax }{ $line_break }{ $line_break }管理智能体配对码。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }{ $line_break }子命令：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }生成配对码{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }撤销当前配对码{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing } 没有编入此构建

journal.cli.host.mcp.pairing.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }撤销当前配对码。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.mcp.permission.categories = 类别：{ $categories }

journal.cli.host.mcp.permission.clear.help = usage: { $syntax }{ $line_break }{ $line_break }清除一个连接的权限。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }bearer 令牌连接，按它的标签{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }{ $term } 连接，按客户端 ID{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }使用 { $flag }，当一个客户端 ID 有多项授权时，用它指定其中一项{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = 已清除连接 { $connection } 的权限。

journal.cli.host.mcp.permission.connection = 连接：{ $connection }

journal.cli.host.mcp.permission.evaluation = 评估：{ $evaluation }

journal.cli.host.mcp.permission.generation = 第 { $generation } 代

journal.cli.host.mcp.permission.help = usage: { $syntax }{ $line_break }{ $line_break }管理连接的权限。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }{ $line_break }子命令：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }显示权限，可以是每一个连接，或一个{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }设置一个连接的权限{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }清除一个连接的权限{ $line_break }

journal.cli.host.mcp.permission.list.facets = { $connection }{ $tab }第 { $generation } 代{ $tab }评估：{ $evaluation }{ $tab }读取：分面（{ $facets }）

journal.cli.host.mcp.permission.list.none = { $connection }{ $tab }第 { $generation } 代{ $tab }评估：{ $evaluation }{ $tab }无读取权限

journal.cli.host.mcp.permission.list.whole = { $connection }{ $tab }第 { $generation } 代{ $tab }评估：{ $evaluation }{ $tab }读取：{ $literal_whole_journal }

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = 尚未配置任何 { $literal_mcp } 连接的权限。

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = 未给连接 { $connection } 配置权限。

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = 此构建未编入 { $command_solstone_journal_mcp_permission } 管理功能

journal.cli.host.mcp.permission.permission.no.permission.configured = 权限：没有配置权限

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: 从以下类别中选择一项：{ $categories }

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: 选择地点详细程度：{ $levels }

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag } 需要 { $category_flag }

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = 地点详细程度：{ $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = 读取：{ $space_7 }未配置读取权限

journal.cli.host.mcp.permission.scope.facets = 读取范围：分面（{ $facets }）

journal.cli.host.mcp.permission.scope.whole = 读取范围：{ $literal_whole_journal }

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }设置 { $flag } 时的地点详细程度：{ $values }（默认：{ $default }）{ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = usage: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }设置一个连接的权限。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }bearer 令牌连接，按它的标签{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }{ $term } 连接，按客户端 ID{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }使用 { $flag }，当一个客户端 ID 有多项授权时，用它指定其中一项{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }此连接可以读取的一个种类（每个种类重复一次）{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }对于 journal 读取，仅限此分面，按名称；更多则重复（默认：整个 journal）{ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = 已为连接 { $connection } 设置 { $literal_mcp } 读取权限（第 { $generation } 代）。

journal.cli.host.mcp.permission.show.help = usage: { $syntax }{ $line_break }{ $line_break }显示权限，可以是每一个连接，或其中一个。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }bearer 令牌连接，按它的标签{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }{ $term } 连接，按客户端 ID{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }使用 { $flag }，当一个客户端 ID 有多项授权时，用它指定其中一项{ $line_break }

journal.cli.host.mcp.probe.help = usage: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }以指定连接的身份发起一次 { $term_8 } 读取，无需打开端口。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }bearer 令牌连接，按它的标签{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }{ $term_16 } 连接，按客户端 ID{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }使用 { $flag_18 }，当一个客户端 ID 有多项授权时，用它指定其中一项{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }要调用的工具{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }该工具的参数，作为 { $term } 对象{ $line_break }

journal.cli.host.mcp.service.help = usage: { $syntax }{ $line_break }{ $line_break }运行 { $term } 端点。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = mcp 服务失败：{ $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service } 没有编入此构建

journal.cli.host.mcp.status.capability.compiled.in.true = 能力已编入：true

journal.cli.host.mcp.status.capability.disabled = 能力：已停用

journal.cli.host.mcp.status.capability.enabled = 能力：已启用

journal.cli.host.mcp.status.capability.error = 能力：错误

journal.cli.host.mcp.status.help = usage: { $syntax }{ $line_break }{ $line_break }显示 { $term } 端点状态。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.mcp.status.lan.disabled = 局域网连接途径：端口 { $port } 已关闭

journal.cli.host.mcp.status.lan.enabled = 局域网连接途径：已在端口 { $port } 启用

journal.cli.host.mcp.status.local.disabled = 本机连接途径：未在 { $resource } 启用

journal.cli.host.mcp.status.local.enabled = 本机连接途径：已在 { $resource } 启用

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = { $literal_mcp } 仅显示能力和配置状态，无法说明服务是否正在运行。

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: 无法读取 bearer 令牌账本：{ $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: 无法读取 { $literal_mcp } 能力配置：{ $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status } 没有编入此构建

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: { $literal_mcp } 能力配置无效：{ $error }

journal.cli.host.mcp.status.token.count = 令牌数量：{ $count }

journal.cli.host.mcp.status.token.unavailable = 令牌数量：不可用

journal.cli.host.mcp.token.create.help = usage: { $syntax }{ $line_break }{ $line_break }为连接创建一个 bearer 令牌。该令牌只显示一次。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }此令牌所属连接的名称{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = 已为标签 { $label } 创建 bearer 令牌。

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = 在智能体连接之前授予读取权限。已先连上的智能体会继续使用旧的工具列表，直到重新连接。

journal.cli.host.mcp.token.help = usage: { $syntax }{ $line_break }{ $line_break }管理 { $term } bearer 令牌。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }{ $line_break }子命令：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }为连接创建一个 bearer 令牌{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }列出令牌{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }撤销一个令牌{ $line_break }

journal.cli.host.mcp.token.list.help = usage: { $syntax }{ $line_break }{ $line_break }列出每个令牌的标签及其创建时间。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.mcp.token.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }撤销一个标签的 bearer 令牌。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }要撤销的令牌标签{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = 已撤销标签 { $label } 对应的 bearer 令牌。

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = 立即保存此令牌。它不会再次显示，也无法恢复：

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = 此构建未编入 { $command_solstone_journal_mcp_token } 管理功能

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = 在你为其设置权限之前，使用此令牌的智能体只能看到 { $literal_save_memory } 和 { $literal_recall_memory }。要应用 everyday 预设以允许读取 journal 以及在可用时读取和建议卡片（如仅限读取指定分面，添加 { $literal_facet } NAME；卡片仍覆盖整个 journal）：

journal.cli.host.mcp.usage = usage: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = usage: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: error: { $option } 已不再支持。把分面选择放到目标 { $term }；例如，{ $path }

journal.cli.host.navigate.help = usage: { $syntax }{ $line_break }{ $line_break }让浏览器打开一个路径。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }{ $term } 要打开的路径。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = 打开：{ $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: error: { $literal_1 } 套接字不可用：{ $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: error: 无法编码 { $literal_1 } 请求：{ $error }

journal.cli.host.navigate.usage = usage: { $syntax }{ $line_break }

journal.cli.host.open.help = usage: { $syntax }{ $line_break }{ $line_break }用一次性链接在浏览器中打开你的 journal。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }要打开的页面（默认：/）{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }打印一次性链接，而不是打开浏览器{ $line_break }

journal.cli.host.open.mint.could.not.make.link = 你的 journal 无法生成链接：{ $error }

journal.cli.host.open.mint.could.not.make.link.try = 你的 journal 无法生成链接。再试一次。

journal.cli.host.open.mint.response.from.could.not.be = 无法读取你的 journal 的响应。再试一次。

journal.cli.host.open.run.browser.could.not.be.opened = 这里无法打开浏览器。加上 { $literal_1 } 再运行此命令，然后在一分钟内打开输出的链接。

journal.cli.host.open.run.open.it.from.another.computer = 要从另一台电脑打开 journal，先通过 { $literal_1 } 转发 journal 的端口，并保持该终端打开：

journal.cli.host.open.run.open.url.path = 打开你的 journal：{ $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = 你的 journal 没有在这台电脑的这个账户下运行，因此没有可打开的内容。运行 { $literal_1 } 来启动。

journal.cli.host.open.socket.linux.old.running.older.than.this.command = 正在运行的 journal 比此命令旧。先运行 { $literal_1 }，再运行 { $literal_2 }，然后重试。

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = 你的 journal 没有在这台电脑的这个账户下运行，因此没有可打开的内容。打开 journal 应用来启动它。

journal.cli.host.open.socket.mac.old.running.older.than.this.command = 正在运行的 journal 比此命令旧。退出 journal 应用，再次打开，然后再试一次。

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = 你的 journal 没有在这台电脑的这个账户下运行，因此没有可打开的内容。从 journal 应用启动它，然后再试一次。

journal.cli.host.open.socket.windows.old.running.older.than.this.command = 正在运行的 journal 比此命令旧。从 journal 应用重启它，然后再试一次。

journal.cli.host.open.usage = usage: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: error: 参数 { $flag }: 需要正好一个参数

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: error: 参数 { $flag }: 需要正好一个参数

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: error: 参数 { $flag }: 无效的整数

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: error: 参数 { $flag }: 无效的整数：'{ $value }'

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: error: 参数 { $flag }: 必须在 1 和 65535 之间

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: error: 缺少以下参数：{ $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: error: 无法识别的参数：{ $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: error: 无法识别的参数：{ $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: error: 参数 { $flag }: 无效的整数：'{ $value }'

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: error: 参数 { $flag }: 必须在 1 和 65535 之间

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: error: 参数 { $flag }: 需要正好一个参数

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: error: 路径中的 token 必须是有效的 Unicode

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: error: 无法识别的参数：{ $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: error: { $name } 后需要参数

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: error: { $flag } 必须在 1 和 1000 之间

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: error: { $name } 不能为空

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: error: 未知选项 { $other }；已接受：{ $flag }，{ $flag_2 }，{ $flag_3 }，{ $flag_4 }，{ $flag_5 }，{ $flag_6 }，{ $flag_7 }，{ $flag_8 }，{ $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: error: 无法识别的 { $subcommand } 参数：{ $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: error: 无效 { $term } 命令：{ $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: error: client-id 必须是有效的 { $term }，且不能为空

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: error: 需要正好一个 { $flag } { $argument } 参数

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: error: 缺少以下参数：{ $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: error: 无效 { $term } oauth 命令：{ $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: error: 缺少以下参数：{ $literal }，{ $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: error: 需要可选的 { $syntax } 参数

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: error: 无效 { $term } 配对命令：{ $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: error: 缺少以下参数：{ $literal }，{ $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: error: 未知的连接途径，从以下选项中选择一项：{ $literal }、{ $literal_2 }、{ $literal_3 }、{ $literal_4 }

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: error: 无效 { $term } 权限命令：{ $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: error: 至少需要一个 { $flag }

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: error: 类别不能为空

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: error: 类别必须是有效的 { $term }，且不能为空

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: error: { $flag } 后需要参数

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: error: { $flag } 后需要参数

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: error: { $flag } 后需要参数

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: error: 分面名称不能为空

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: error: 分面名称必须是有效的 { $term }，且不能为空

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: error: 地点详细程度不能为空

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: error: 地点详细程度必须是有效的 { $term }，且不能为空

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: error: { $flag } 只能给出一次

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: error: 缺少以下参数：{ $literal }，{ $literal_2 }，{ $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: error: { $flag } 是必需的

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: error: { $flag } 后需要参数

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: error: { $flag } 后需要参数

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: error: { $flag } 是必需的

journal.cli.host.parser.mcp.required.v2 = { $command }: error: 缺少以下参数：{ $literal_0 }，{ $literal }，{ $literal_2 }，{ $literal_3 }，{ $literal_4 }，{ $literal_5 }，{ $literal_6 }，{ $literal_7 }，{ $literal_8 }，{ $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: error: { $flag } 不能与 { $flag_2 } 同时使用

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: error: created 时间戳不能为空

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: error: created 时间戳必须是有效的 { $term }，且不能为空

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: error: { $flag } 后需要参数

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: error: { $flag } 后需要参数

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: error: { $flag } 后需要参数

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: error: oauth client-id 不能为空

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: error: oauth client-id 必须是有效的 { $term }，且不能为空

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: error: 必须指定 { $flag } 或 { $flag_2 } 中的一项

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: error: 只能指定 { $flag } 或 { $flag_2 } 中的一项

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: error: 令牌标签不能为空

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: error: 令牌标签必须是有效的 { $term }，且不能为空

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: error: 意外的参数：{ $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: error: 缺少以下参数：{ $literal }，{ $literal_2 }，{ $literal_3 }，{ $literal_4 }，{ $literal_5 }，{ $literal_6 }，{ $literal_7 }，{ $literal_8 }，{ $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: error: 无效 { $term } 令牌命令：{ $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: error: 需要正好一个 { $flag } { $argument } 参数

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: error: 标签必须是有效的 { $term }，且不能为空

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: error: 缺少以下参数：{ $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: error: 缺少以下参数：{ $literal }，{ $literal_2 }，{ $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: error: 无法识别的参数：{ $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: error: 选择无效：{ $value }（从以下项中选择 { $literal }）

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: error: 缺少以下参数：{ $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: error: 无法识别的参数：{ $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: error: 参数 { $flag }: 不能重复

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: error: 参数 { $flag }: 需要正好一个参数

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: error: 参数 { $flag }: 无效的整数

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: error: 日期必须是八位数字（{ $argument }），实际是 { $value }

journal.cli.host.process.admission = journal 进程准入失败：{ $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils}:读取 { $path } 时出错：{ $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: 没有活动的配对码

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: 没有这样的 { $literal_oauth } 客户端

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = 监督进程启动失败：{ $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = 监督进程生命周期关闭失败：cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: 标签 { $label } 已有 bearer 令牌

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: 标签无效：{ $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: 标签 { $label } 没有对应的 bearer 令牌

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: 查询 oauth 存储失败：{ $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: 查询令牌存储失败：{ $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp }: 找到多项匹配 { $literal_client_id } { $client_id } 的 { $literal_oauth } 授权，指定 { $literal_created } { $timestamp_arg }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: 标签 { $label } 没有对应的 bearer 令牌

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: 找不到匹配 { $literal_client_id } { $client_id } 的 { $literal_oauth } 授权

journal.cli.host.schedule.help = usage: { $syntax }{ $line_break }{ $line_break }显示计划任务{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }启用调试日志{ $line_break }

journal.cli.host.schedule.usage = usage: { $syntax }{ $line_break }

journal.cli.host.sense.help = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }统一的观测文件处理器{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }处理特定日期的文件（{ $argument } 格式），而不是持续查看{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }使用 { $flag } 时屏幕描述任务的最大并发数（默认：1）。{ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }删除现有的屏幕或音频输出并重新处理（需要 { $flag }）{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }筛选到特定段（{ $argument_19 } 格式，需要 { $flag }）{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }筛选到特定流（需要 { $flag }）{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }显示将会处理的内容（或使用 { $flag_14 } 时将删除的内容），且不做更改{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }启用调试日志{ $line_break }

journal.cli.host.sense.sense.batch.failed = sense 批处理失败：{ $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = sense 父进程丢失准入失败：{ $error }

journal.cli.host.sense.service.sense.service.failed = sense 服务失败：{ $class }

journal.cli.host.sense.usage = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = error: 意外的参数 '{ $text }'；把端口作为 { $flag } { $port }

journal.cli.host.service.argument.range = error: 意外的参数 '{ $text }'；把 1 到 65535 之间的端口作为 { $flag } { $argument }

journal.cli.host.service.argument.unexpected = error: 意外的参数 '{ $text }'；把端口作为 { $flag } { $argument }

journal.cli.host.service.conflicting.absent.systemd.state = { $systemd } 报告的服务不存在状态相互矛盾

journal.cli.host.service.could.not.clear.the.service.s.ready.state = 无法清除服务的就绪状态：{ $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = 无法从 { $path } 找到 { $solstone } 安装

journal.cli.host.service.could.not.resolve.journal = 无法解析 journal

journal.cli.host.service.could.not.resolve.the.solstone.executable = 无法解析 { $solstone } 可执行文件：{ $error }

journal.cli.host.service.could.not.verify.the.saved.installation = 无法校验已保存的安装：{ $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = 无法校验 { $solstone } 安装：{ $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = 无法校验 { $solstone } 设置存储：{ $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = 无法确认服务使用的是这个 journal。运行 "{ $setup }" 更新保存的位置。

journal.cli.host.service.create.service.directory = 创建服务目录：{ $source }

journal.cli.host.service.create.service.health.directory = 创建服务运行状况目录：{ $source }

journal.cli.host.service.duplicate.systemd.property = { $systemd } 属性重复：{ $key }

journal.cli.host.service.entry.is.not.a.regular.file = 条目不是普通文件

journal.cli.host.service.error.details = 错误：{ $detail }

journal.cli.host.service.executable.parent = 服务可执行文件没有上级目录

journal.cli.host.service.file.absent = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝 { $path }：不存在
   [install] 安装被拒绝 { $path }：不存在
   [operate] 操作被拒绝 { $path }：不存在
   [restart] 重启被拒绝 { $path }：不存在
   [route-repair] 路由修复被拒绝 { $path }：不存在
   [status] 查看状态被拒绝 { $path }：不存在
   [stop] 停止被拒绝 { $path }：不存在
   *[uninstall] 卸载被拒绝 { $path }：不存在

}

journal.cli.host.service.file.foreign = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝 { $path }：未被识别为 journal 创建的服务文件
   [install] 安装被拒绝 { $path }：未被识别为 journal 创建的服务文件
   [operate] 操作被拒绝 { $path }：未被识别为 journal 创建的服务文件
   [restart] 重启被拒绝 { $path }：未被识别为 journal 创建的服务文件
   [route-repair] 路由修复被拒绝 { $path }：未被识别为 journal 创建的服务文件
   [status] 查看状态被拒绝 { $path }：未被识别为 journal 创建的服务文件
   [stop] 停止被拒绝 { $path }：未被识别为 journal 创建的服务文件
   *[uninstall] 卸载被拒绝 { $path }：未被识别为 journal 创建的服务文件

}

journal.cli.host.service.file.managed = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝 { $path }：受管理
   [install] 安装被拒绝 { $path }：受管理
   [operate] 操作被拒绝 { $path }：受管理
   [restart] 重启被拒绝 { $path }：受管理
   [route-repair] 路由修复被拒绝 { $path }：受管理
   [status] 查看状态被拒绝 { $path }：受管理
   [stop] 停止被拒绝 { $path }：受管理
   *[uninstall] 卸载被拒绝 { $path }：受管理

}

journal.cli.host.service.file.unknown = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝 { $path }：无法校验服务文件：{ $cause }
   [install] 安装被拒绝 { $path }：无法校验服务文件：{ $cause }
   [operate] 操作被拒绝 { $path }：无法校验服务文件：{ $cause }
   [restart] 重启被拒绝 { $path }：无法校验服务文件：{ $cause }
   [route-repair] 路由修复被拒绝 { $path }：无法校验服务文件：{ $cause }
   [status] 查看状态被拒绝 { $path }：无法校验服务文件：{ $cause }
   [stop] 停止被拒绝 { $path }：无法校验服务文件：{ $cause }
   *[uninstall] 卸载被拒绝 { $path }：无法校验服务文件：{ $cause }

}

journal.cli.host.service.incomplete.systemd.property.set = { $systemd } 属性不完整

journal.cli.host.service.inspect.launchd.directory = 查看 { $launchd } 目录：{ $error }

journal.cli.host.service.inspect.service.directory = 查看服务目录：{ $error }

journal.cli.host.service.inspect.service.health.directory = 查看服务运行状况目录：{ $error }

journal.cli.host.service.inspect.service.journal.root = 查看服务的 journal 根目录：{ $error }

journal.cli.host.service.inspect.stale.launchd.unit = 查看已过时的 { $launchd } 单元：{ $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = 等待新 journal 文件夹期间，安装发生了变化

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd } 已接受卸载请求，但服务仍然存在

journal.cli.host.service.launchd.directory.is.not.a.real.directory = { $launchd } 目录不是真实目录

journal.cli.host.service.launchd.observation.was.not.utf = { $launchd } 的输出不是有效的 UTF-8

journal.cli.host.service.launchd.omitted.or.malformed.arguments = { $launchd } 未提供参数，或参数格式错误

journal.cli.host.service.launchd.omitted.the.runtime.state = { $launchd } 省略了运行时状态

journal.cli.host.service.malformed.systemd.property = { $systemd } 属性格式错误

journal.cli.host.service.manager.disable.service = 停用服务失败：{ $result }

journal.cli.host.service.manager.disable.stale.service = 停用已过时的服务失败：{ $result }

journal.cli.host.service.manager.enable.service = 启用服务失败：{ $result }

journal.cli.host.service.manager.load.installed.service = 加载已安装的服务失败：{ $result }

journal.cli.host.service.manager.load.service = 加载服务失败：{ $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = 更改 journal 文件夹后加载服务失败：{ $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = 更改 journal 文件夹后重新加载服务失败：{ $result }

journal.cli.host.service.manager.reload.systemd = 重新加载 systemd 失败：{ $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = 为路由修复重新加载 systemd 失败：{ $result }

journal.cli.host.service.manager.request.launchd.unload = 请求 launchd 卸载失败：{ $result }

journal.cli.host.service.manager.restart.service = 重启服务失败：{ $result }

journal.cli.host.service.manager.restart.service.for.route.repair = 为路由修复重启服务失败：{ $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = 更改 journal 文件夹后启动失败：{ $result }

journal.cli.host.service.manager.start.service = 启动服务失败：{ $result }

journal.cli.host.service.manager.stop.service = 停止服务失败：{ $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = 更改 journal 文件夹之前停止服务失败：{ $result }

journal.cli.host.service.manager.stop.service.before.restart = 重启之前停止服务失败：{ $result }

journal.cli.host.service.manager.stop.stale.service = 停止过时服务失败：{ $result }

journal.cli.host.service.manager.unload.stale.launchd.service = 卸载过时的 launchd 服务失败：{ $result }

journal.cli.host.service.manager.unload.stale.service = 卸载过时服务失败：{ $result }

journal.cli.host.service.metadata = 元数据：{ $error }

journal.cli.host.service.open.your.journal = 打开你的 journal：{ $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = 打开你的 journal：{ $open }

journal.cli.host.service.parse.stale.launchd.unit = 解析过时项 { $launchd } 单元：{ $error }

journal.cli.host.service.port.invalid = error: 无效的端口 '{ $value }'

journal.cli.host.service.preserved.service.unit = 已保留的服务单元 { $path }

journal.cli.host.service.read = read: { $error }

journal.cli.host.service.ready.timeout = 服务在 120 秒内没有就绪

journal.cli.host.service.recheck.stale.launchd.unit = 重新检查过时项 { $launchd } 单元：{ $error }

journal.cli.host.service.registration.a.different.unit.answers.to.this.name = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [clean-stale-launchd-service] 清理已过时的 launchd 服务被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成清理已过时的 launchd 服务。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [install] 安装被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成安装。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [operate] 操作被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成操作。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [start-after-changing-journal-folder] 更改 journal 文件夹后启动被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹后启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [status] 查看状态被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成查看状态。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [stop] 停止被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [uninstall] 卸载被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [up] 启动被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [verify-service-stop] 确认服务已停止被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成确认服务已停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   *[verify-unload] 确认已卸载被拒绝：有另一个单元响应此名称。journal 不会覆盖它。如果是有意这样配置的，自行完成确认已卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本

}

journal.cli.host.service.registration.the.launch.agent.is.not.the.one.journal.manages = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [clean-stale-launchd-service] 清理已过时的 launchd 服务被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成清理已过时的 launchd 服务。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [install] 安装被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成安装。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [operate] 操作被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成操作。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [start-after-changing-journal-folder] 更改 journal 文件夹后启动被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹后启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [status] 查看状态被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成查看状态。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [stop] 停止被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [uninstall] 卸载被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [up] 启动被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [verify-service-stop] 确认服务已停止被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成确认服务已停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   *[verify-unload] 确认已卸载被拒绝：该 launch agent 不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成确认已卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本

}

journal.cli.host.service.registration.the.launch.agent.s.program.is.not.a.journal = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [clean-stale-launchd-service] 清理已过时的 launchd 服务被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成清理已过时的 launchd 服务。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [install] 安装被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成安装。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [operate] 操作被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成操作。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [start-after-changing-journal-folder] 更改 journal 文件夹后启动被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹后启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [status] 查看状态被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成查看状态。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [stop] 停止被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [uninstall] 卸载被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [up] 启动被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [verify-service-stop] 确认服务已停止被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成确认服务已停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   *[verify-unload] 确认已卸载被拒绝：该 launch agent 的程序不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成确认已卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本

}

journal.cli.host.service.registration.the.unit.carries.a.drop.in.journal.did.not = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [clean-stale-launchd-service] 清理已过时的 launchd 服务被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成清理已过时的 launchd 服务。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [install] 安装被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成安装。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [operate] 操作被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成操作。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [start-after-changing-journal-folder] 更改 journal 文件夹后启动被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹后启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [status] 查看状态被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成查看状态。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [stop] 停止被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [uninstall] 卸载被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [up] 启动被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [verify-service-stop] 确认服务已停止被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成确认服务已停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   *[verify-unload] 确认已卸载被拒绝：该单元带有一份 journal 没有写入的 drop-in 配置。journal 不会覆盖它。如果是有意这样配置的，自行完成确认已卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本

}

journal.cli.host.service.registration.the.unit.file.is.not.the.one.journal.manages = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [clean-stale-launchd-service] 清理已过时的 launchd 服务被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成清理已过时的 launchd 服务。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [install] 安装被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成安装。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [operate] 操作被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成操作。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [start-after-changing-journal-folder] 更改 journal 文件夹后启动被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹后启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [status] 查看状态被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成查看状态。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [stop] 停止被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [uninstall] 卸载被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [up] 启动被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [verify-service-stop] 确认服务已停止被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成确认服务已停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   *[verify-unload] 确认已卸载被拒绝：该单元文件不是 journal 所管理的。journal 不会覆盖它。如果是有意这样配置的，自行完成确认已卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本

}

journal.cli.host.service.registration.the.unit.is.in.an.unexpected.state = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [clean-stale-launchd-service] 清理已过时的 launchd 服务被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成清理已过时的 launchd 服务。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [install] 安装被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成安装。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [operate] 操作被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成操作。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [start-after-changing-journal-folder] 更改 journal 文件夹后启动被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹后启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [status] 查看状态被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成查看状态。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [stop] 停止被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [uninstall] 卸载被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [up] 启动被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [verify-service-stop] 确认服务已停止被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成确认服务已停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   *[verify-unload] 确认已卸载被拒绝：该单元处于意外状态。journal 不会覆盖它。如果是有意这样配置的，自行完成确认已卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本

}

journal.cli.host.service.registration.the.unit.s.execstart.is.not.a.journal.launcher = { $operation ->
   [change-journal-folder] 更改 journal 文件夹被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [clean-stale-launchd-service] 清理已过时的 launchd 服务被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成清理已过时的 launchd 服务。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [install] 安装被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成安装。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [operate] 操作被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成操作。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [start-after-changing-journal-folder] 更改 journal 文件夹后启动被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成更改 journal 文件夹后启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [status] 查看状态被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成查看状态。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [stop] 停止被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [uninstall] 卸载被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [up] 启动被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成启动。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   [verify-service-stop] 确认服务已停止被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成确认服务已停止。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本
   *[verify-unload] 确认已卸载被拒绝：该单元的 ExecStart 不是 journal 启动器。journal 不会覆盖它。如果是有意这样配置的，自行完成确认已卸载。在 Linux 上，运行 "{ $restart_command }"，然后用 "{ $inspect_command }" 确认正在运行的版本

}

journal.cli.host.service.registration.unknown = { $operation ->
   [change-journal-folder] 更改 journal 文件夹时无法检查服务注册：{ $cause }
   [clean-stale-launchd-service] 清理过时的 launchd 服务时无法检查服务注册：{ $cause }
   [install] 安装时无法检查服务注册：{ $cause }
   [operate] 操作时无法检查服务注册：{ $cause }
   [start-after-changing-journal-folder] 更改 journal 文件夹后启动时无法检查服务注册：{ $cause }
   [status] 查看状态时无法检查服务注册：{ $cause }
   [stop] 停止时无法检查服务注册：{ $cause }
   [uninstall] 卸载时无法检查服务注册：{ $cause }
   [up] 启动时无法检查服务注册：{ $cause }
   [verify-service-stop] 确认服务已停止时无法检查服务注册：{ $cause }
   *[verify-unload] 确认已卸载时无法检查服务注册：{ $cause }

}

journal.cli.host.service.remove.service.unit = 移除服务单元：{ $error }

journal.cli.host.service.remove.stale.launchd.unit = 移除过时的 { $launchd } 单元：{ $error }

journal.cli.host.service.removed = 已移除 { $path }

journal.cli.host.service.removed.stale.launchd.plist = 已移除过时的 { $launchd } plist { $path }

journal.cli.host.service.removed.stale.service.registration = 已移除过时的服务注册

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = 路由修复服务的启动器不是可执行的普通文件

journal.cli.host.service.route.repair.service.launcher.is.unavailable = 路由修复服务的启动器不可用：{ $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = 路由修复服务单元的命令尾部无效

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = 路由修复服务单元的 { $exec_start } 无效

journal.cli.host.service.route.repair.service.unit.has.no.execstart = 路由修复服务单元没有 { $exec_start }

journal.cli.host.service.route.repair.service.unit.is.not.utf = 路由修复服务单元不是 UTF-8

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = 运行 "{ $setup }" 或 "{ $install }" 来安装。

journal.cli.host.service.scan.launchd.directory = 扫描 { $launchd } 目录：{ $error }

journal.cli.host.service.scan.launchd.entry = 扫描 { $launchd } 条目：{ $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = 更改 journal 文件夹期间，服务开始运行

journal.cli.host.service.service.command.output.exceeded.kib = 服务命令输出超过 256 KiB

journal.cli.host.service.service.command.output.failed = 服务命令输出失败：{ $error }

journal.cli.host.service.service.command.spawn.failed = 服务命令拉起失败：{ $error }

journal.cli.host.service.service.command.timed.out = 服务命令超时

journal.cli.host.service.service.command.wait.failed = 服务命令等待失败：{ $error }

journal.cli.host.service.service.directory.contains.unsafe.component = 服务目录包含不安全的路径成分

journal.cli.host.service.service.directory.escaped.home = 服务目录超出主目录范围

journal.cli.host.service.service.enabled = 服务已启用

journal.cli.host.service.service.health.path.is.not.a.real.directory = 服务运行状况路径不是真实目录

journal.cli.host.service.service.home = 服务主目录：{ $error }

journal.cli.host.service.service.install.could.not.resolve.journal = 服务安装：无法解析 journal

journal.cli.host.service.service.install.current.executable.has.no.directory = 服务安装：当前可执行文件没有目录

journal.cli.host.service.service.install.invalid.installation.identity.arguments = 服务安装：安装身份参数无效：{ $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = 服务安装需要安装身份参数

journal.cli.host.service.service.installed = 服务：已安装

journal.cli.host.service.service.journal.root.is.not.a.real.directory = 服务的 journal 根目录不是真实目录

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = 服务启动器不是可执行的普通文件

journal.cli.host.service.service.launcher.is.unavailable = 服务启动器不可用：{ $error }

journal.cli.host.service.service.loaded.into.launchd = 服务已加载到 { $launchd }

journal.cli.host.service.service.lock = 服务锁：{ $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = 服务管理只支持 linux 和 mac

journal.cli.host.service.service.not.installed = 服务：未安装

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = 服务未安装。先运行 "{ $install }"。

journal.cli.host.service.service.path.is.not.utf = 服务路径不是 UTF-8

journal.cli.host.service.service.registration.has.no.matching.managed.file = 服务注册没有匹配的受管理文件

journal.cli.host.service.service.registration.has.no.valid.port = 服务注册没有有效端口

journal.cli.host.service.service.restarted = 服务已重启

journal.cli.host.service.service.runtime.state.was.unexpected = { $operation ->
   [change-journal-folder] 更改 journal 文件夹时，运行状态与预期不符
   [clean-stale-launchd-service] 清理已过时的 launchd 服务时，运行状态与预期不符
   [install] 安装时，运行状态与预期不符
   [operate] 操作时，运行状态与预期不符
   [start-after-changing-journal-folder] 更改 journal 文件夹后启动时，运行状态与预期不符
   [status] 查看状态时，运行状态与预期不符
   [stop] 停止时，运行状态与预期不符
   [uninstall] 卸载时，运行状态与预期不符
   [up] 启动时，运行状态与预期不符
   [verify-service-stop] 确认服务已停止时，运行状态与预期不符
   *[verify-unload] 确认已卸载时，运行状态与预期不符

}

journal.cli.host.service.service.started = 服务已启动

journal.cli.host.service.service.stderr.reader.panicked = 服务 stderr 读取发生严重错误中止

journal.cli.host.service.service.stderr.unavailable = 服务 stderr 不可用

journal.cli.host.service.service.stdout.reader.panicked = 服务 stdout 读取发生严重错误中止

journal.cli.host.service.service.stdout.unavailable = 服务 stdout 不可用

journal.cli.host.service.service.stopped = 服务已停止

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = 服务已停止，但无法清除它的就绪状态：{ $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = 发布之前服务单元已改变；没有写入任何内容

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = 操作期间服务单元已改变；已保留替换件

journal.cli.host.service.service.unit.has.no.parent = 服务单元没有上级

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = 服务单元没有受信任的主目录上级

journal.cli.host.service.service.unit.publication.failed = 服务单元发布失败：{ $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = 服务单元已发布，但持久性不确定：{ $other }

journal.cli.host.service.service.was.not.installed = 服务未曾安装

journal.cli.host.service.sign.in.invalid = 错误：{ $flag } 期望 { $literal } 或 { $literal_3 }

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = 已过时的 { $launchd } plist 在清理时发生变化；已保留 { $path }

journal.cli.host.service.stale.launchd.unit.has.a.foreign.label = 已过时的 { $launchd } 单元有一个外来标签

journal.cli.host.service.stale.launchd.unit.has.conflicting.program.fields = 已过时的 { $launchd } 单元的程序字段互相冲突

journal.cli.host.service.stale.launchd.unit.has.no.label = 已过时的 { $launchd } 单元没有标签

journal.cli.host.service.stale.launchd.unit.has.no.launcher = 已过时的 { $launchd } 单元没有启动器

journal.cli.host.service.stale.launchd.unit.is.foreign.or.unrecognized = 已过时的 { $launchd } 单元是外来的或无法识别

journal.cli.host.service.stale.launchd.unit.is.not.a.dictionary = 已过时的 { $launchd } 单元不是字典

journal.cli.host.service.state.running = 状态：正在运行（{ $manager }）

journal.cli.host.service.state.stopped = 状态：已停止

journal.cli.host.service.subcommand.unknown = 未知的子命令：{ $value }；可用：{ $literal }

journal.cli.host.service.systemd.observation.was.not.utf = { $systemd } 的输出不是有效的 UTF-8

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = 先前的服务在替换前没有停止

journal.cli.host.service.the.solstone.executable.has.no.containing.directory =  { $solstone } 可执行文件没有所在目录

journal.cli.host.service.unit.exceeds.mib = 单元超过 1 MiB

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = 单元路径没有受信任的主目录上级

journal.cli.host.service.unrecognized.systemd.active.substate.pair = 无法识别 { $systemd } 活动/子状态对

journal.cli.host.service.unsafe.service.directory = 不安全的服务目录：{ $path }

journal.cli.host.service.usage = 用法：{ $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $spaces_2 }（默认：5015；仅限 { $term }）{ $line_break }{ $spaces_7 }{ $syntax_7 }{ $spaces_2 }（重启；未安装服务时 { $flag } 不执行操作）{ $line_break }{ $spaces_7 }{ $syntax_9 }{ $spaces_29 }（启动并显示状态；服务必须已安装）{ $line_break }{ $spaces_7 }{ $syntax_11 }{ $spaces_27 }（停止）{ $line_break }

journal.cli.host.service.windows.only = 此服务命令只在 Windows 上可用

journal.cli.host.service.wrote = 已写入 { $path }

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }绑定地址：{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: error: 参数 { $literal }: 无效的选择：'{ $value }'（从以下项中选择 { $literal_3 }）

journal.cli.host.settings.convey.help = usage: { $syntax }{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }显示 convey 绑定地址和仪表盘 { $term } 状态{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.settings.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: error: 参数 { $literal }: 无效的选择：'{ $value }'（从以下项中选择 { $literal_3 }）

journal.cli.host.settings.error.unrecognized.arguments = { $command }: error: 无法识别的参数：{ $value }

journal.cli.host.settings.help = usage: { $syntax }{ $line_break }{ $line_break }管理本机 journal 设置{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }管理 convey 设置{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }启用调试日志{ $line_break }

journal.cli.host.settings.open = 用以下命令打开：{ $space_6 }{ $command }

journal.cli.host.settings.port.read = 错误：{ $path }：{ $detail }

journal.cli.host.settings.status.help = usage: { $syntax }{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }打印机器可读的状态。{ $line_break }

journal.cli.host.settings.url = 仪表盘 URL：{ $space_5 }{ $url }

journal.cli.host.settings.usage = usage: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: error: { $detail }

journal.cli.host.setup.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 }（仅限 { $term }）{ $line_break }

journal.cli.host.spl.help = usage: { $syntax }{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }启用调试日志{ $line_break }

journal.cli.host.spl.service.spl.service.failed = spl 服务失败：{ $class }

journal.cli.host.spl.usage = usage: { $syntax }{ $line_break }

journal.cli.host.start.help = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }查看 journal 的系统运行状况{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } 端口（0 表示自动选择可用端口）{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }停用午夜的每日处理任务{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }不要启动 { $term_17 } 服务器（调试时手动运行{ $line_break }{ $spaces_21 }该服务器）{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }不要启动专用网络中继{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }不要启动 { $term } Web 应用{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }不要初始化或运行调度引擎{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }要求直接父进程保持运行{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }用此路径作为 journal 的根目录，而不是通常的{ $line_break }{ $spaces_21 }journal 解析。{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }已配对设备的连接端口（默认：7657）{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }启用调试日志{ $line_break }

journal.cli.host.start.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = 另一次 { $brand } 启动检测到 journal 最近有活动，正在等待。{ $break_line }这次启动没有在等待期间继续。{ $break_line }稍等片刻，再试一次。

journal.cli.host.supervisor.admission.wait.terminal = 另一次运行的近期状态上报仍然存在。{ $break_line }那次状态上报仍然存在时，solstone 应用没有启动。{ $break_line }稍等片刻，然后再试一次。

journal.cli.host.supervisor.admission.wait.unverifiable = 无法核实启动状态。{ $break_line }稍等片刻，然后再试一次。

journal.cli.host.supervisor.already.running = 你的 journal 已经在运行。{ $break_line }{ $break_line }这次启动未继续，以免影响正在运行的 journal。无需处理。{ $break_line }

journal.cli.host.supervisor.binding.home = 主目录：{ $error }

journal.cli.host.supervisor.binding.installation.root = 安装根目录：{ $error }

journal.cli.host.supervisor.binding.journal.token = journal 令牌：{ $error }

journal.cli.host.supervisor.binding.owner.storage = 拥有者存储：{ $error }

journal.cli.host.supervisor.binding.root.token = 根令牌：{ $error }

journal.cli.host.supervisor.binding.saved.binding = 已保存的绑定：{ $error }

journal.cli.host.supervisor.binding.unreadable = 无法加载已保存的安装绑定

journal.cli.host.supervisor.help = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }查看 journal 的系统运行状况{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } 端口（0 表示自动选择可用端口）{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }停用午夜的每日处理任务{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }不要启动 { $term_17 } 服务器（调试时手动运行{ $line_break }{ $spaces_21 }该服务器）{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }不要启动专用网络中继{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }不要启动 { $term } Web 应用{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }不要初始化或运行调度引擎{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }用此路径作为 journal 的根目录，而不是通常的{ $line_break }{ $spaces_21 }journal 解析。{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }已配对设备的连接端口（默认：7657）{ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }启用调试日志{ $line_break }

journal.cli.host.supervisor.journal.program.folder = 重新安装或卸载会删除此程序文件夹。将 journal 放在此文件夹之外。如果 journal 已经在此文件夹内，退出 journal 应用。如果设置已完成，先运行 "{ $stop }"，再运行 "{ $uninstall }"，并等待服务卸载成功。重新安装或卸载之前，将整个 journal 文件夹移出程序文件夹，再用 `{ $setup }` 选择新位置，将 { $path } 替换为新位置。

journal.cli.host.supervisor.journal.token.mismatch = 无法核实此安装。{ $line_break }运行 "{ $setup }" 进行检查。如果设置成功完成，再试一次。{ $line_break }详细信息：已保存的安装绑定属于另一个 journal

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } 是启动服务器的命令（接受端口参数）。管理服务生命周期，使用 { $service_verb }。你是想运行 { $requested } 吗？

journal.cli.host.supervisor.recovery.closing = 这次启动无法继续。{ $line_break }{ $line_break }上一次运行仍在关闭。稍等片刻，然后再试一次。{ $line_break }{ $line_break }你的记忆未受影响。{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = 详细信息：无法确认辅助进程已停止

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = 详细信息：辅助进程在就绪前已停止

journal.cli.host.supervisor.recovery.identity.establishment = 详细信息：无法识别辅助进程

journal.cli.host.supervisor.recovery.initial.admission.handshake = 详细信息：辅助进程没有及时回应

journal.cli.host.supervisor.recovery.launch = 详细信息：无法启动辅助进程

journal.cli.host.supervisor.recovery.retry = 这次启动无法继续。{ $line_break }{ $line_break }稍等片刻，然后再试一次。{ $line_break }{ $line_break }你的记忆未受影响。{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = 监督进程运行时不可用：{ $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = 监督进程服务捕获不可用：{ $error }

journal.cli.host.supervisor.usage = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = 你的 journal 无法启动，因为这台电脑上的另一个账户正在运行它的 journal。一台电脑同一时间只运行一个 journal，所以等那个账户停止它的 journal 或退出登录后，你的就可以启动。

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = 你的 journal 无法启动，因为端口 { $port } 在这台电脑上已被占用，通常是另一个账户下正在运行的 journal。同一时间这台电脑上只能运行一个 journal。

journal.cli.host.thinking.chatgpt.help = usage: { $syntax }{ $line_break }{ $line_break }管理 { $term } 登录、令牌和模型目录。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }通过浏览器 { $term_9 } 登录 { $term }{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }退出登录并撤销活动的 { $term } 凭据{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }显示当前的 { $term } 认证状态{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }列出可用的 { $term } 模型{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = usage: { $syntax }{ $line_break }{ $line_break }列出可用的 { $term } 模型。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }journal 根目录{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }输出机器可读的 { $term_11 }{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = usage: { $syntax }{ $line_break }{ $line_break }通过浏览器 { $term_4 } 登录 { $term }。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }journal 根目录{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }不要自动打开默认浏览器{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = usage: { $syntax }{ $line_break }{ $line_break }退出登录并撤销活动的 { $term } 凭据。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }journal 根目录{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }移除已保存的凭据文件和注册信息{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = usage: { $syntax }{ $line_break }{ $line_break }显示当前的 { $term } 认证状态。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }journal 根目录{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }输出机器可读的 { $term_11 }{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = { $literal_1 } 认证服务器暂时不可用（429 或 5xx）

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = { $literal_1 } 凭据存储正忙

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = { $literal_1 } 认证服务器拒绝了请求

journal.cli.host.thinking.credential.chatgpt.request.was.code = { $literal_1 } 请求被拒绝：{ $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = { $literal_1 } 服务器返回了格式错误的载荷（缺少或无效的 { $field }）

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = { $literal_1 } 服务器返回了格式错误的载荷

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = 已从服务器收到 { $literal_1 } 的令牌授权，但无法保存到磁盘

journal.cli.host.thinking.credential.i.o.during.credential.operation = 凭据操作期间发生 I/O 错误：{ $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = 与 { $literal_1 } 认证服务器通信时发生网络错误

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: 凭据存储无法读取或已损坏；运行 '{ $literal_1 }'

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = 此 { $literal_1 } 账户不符合条件

journal.cli.host.thinking.help = usage: { $syntax }{ $line_break }{ $line_break }选择 journal 的思考通路，或管理 { $term } 认证。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }设置思考通路（{ $literal }，{ $literal_10 }，或 { $literal_11 }）{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }管理 { $term } 登录和令牌{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = 账户不一致：运行 '{ $literal_1 }'

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = { $literal_1 } 登录失败：{ $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = { $literal_2 } 需要登录：运行 '{ $literal_1 }'

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = 已成功登录 { $literal_1 }。

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = 已退出 { $literal_1 } 登录。

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = 已退出 { $literal_1 } 登录。{ $line_break }要完成退出流程，在你的 { $literal_1 } 账户设置中断开与 solstone 的连接。

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = 方案用量：已拒绝

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = 状态：未登录

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = 状态：已登录

journal.cli.host.thinking.set.lane.help = usage: { $syntax }{ $line_break }{ $line_break }设置 { $literal } 使用的思考通路。{ $line_break }{ $line_break }位置参数：{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }要启用的思考通路。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }{ $argument } 提供商：{ $literal_12 }，{ $literal_13 }，{ $literal_14 }，{ $literal_15 }，或 { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }云端 { $argument } 模型名称{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }journal 根目录{ $line_break }

journal.cli.host.thinking.set.lane.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = usage: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = usage: { $syntax }{ $line_break }{ $line_break }显示交互式的服务、观测、任务和 brain 活动。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }显示此帮助信息并退出{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }启用详细输出{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }启用调试输出{ $line_break }

journal.cli.host.top.usage = usage: { $syntax }{ $line_break }

journal.cli.host.up.help = usage: { $syntax }{ $line_break }{ $line_break }如果已安装的 journal 服务没有在运行，就启动它，然后等到它就绪。{ $line_break }{ $line_break }选项：{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }显示此帮助信息并退出{ $line_break }

journal.cli.host.usage.commands = 用法：{ $line_break }{ $commands }

journal.cli.host.warm.development = GAP 是开发布局中尚未构建、因此未被执行到的同级项；它会按名称报告，但不会导致 warm 失败。

journal.cli.host.warm.inventory = warm 检查主机 maturin { $bindings } 打包末级配置中声明的 { $count } 个原生二进制文件。

journal.cli.host.warm.linux.dynamic = 在 Linux 上，{ $solstone_core_speakers_analyze } 和 { $solstone_core_vad_analyze } 动态加载随包的 { $onnx }，{ $solstone_core_vulkan_probe } 动态加载主机的 { $vulkan } 加载器。warm 验证这些程序能否找到所需的库并启动。这里不判定 { $solstone_core_describe } 是静态链接还是动态链接；wheel 校验仅禁止动态链接 { $ffmpeg }。

journal.cli.host.warm.linux.static = 在 Linux 上，{ $solstone_core }、{ $solstone_core_journal }、{ $solstone_retention }、{ $solstone_core_sol } 和 { $solstone_core_depict } 都静态链接 musl。warm 验证这些程序能启动并运行自身代码，无需验证动态加载器解析。

journal.cli.host.warm.mac = 在 macOS 上，每个 Mach-O 都会链接 { $library }。这一属性非空，但与 Linux 不同：warm 会显示签名、隔离标记和 { $dyld } 的故障。

journal.cli.host.warm.platforms = 受平台限制的 warm 行：{ $rows }。当适用性不包含此主机时，它们报告 NOT APPLICABLE，并且不会导致 warm 失败。

journal.cli.host.warm.repair.development = { $space_2 }修复：在已配置的开发环境中构建此 crate。

journal.cli.host.warm.repair.execution = { $space_2 }修复：先修复报告的主机执行失败，然后在需要时重新安装所属的主机工具。

journal.cli.host.warm.repair.missing = { $space_2 }修复：用创建此环境的那一类安装程序，重新安装或升级所属的主机工具。

journal.cli.host.warm.repair.platform = { $space_2 }修复：此平台无需修复。

journal.cli.host.warm.row.development = GAP { $binary }: { $path } 在开发用可执行文件旁边不存在

journal.cli.host.warm.row.executable = CANNOT LOAD { $binary }: 无法解析当前可执行文件：{ $error }

journal.cli.host.warm.row.exit = RAN { $binary }: 返回退出码 { $code }

journal.cli.host.warm.row.library = CANNOT LOAD { $binary }: 共享库 { $library } 无法加载

journal.cli.host.warm.row.missing = MISSING { $binary }: { $path } 在正在运行的可执行文件旁边不存在

journal.cli.host.warm.row.no.code = CANNOT LOAD { $binary }: 终止时没有退出码

journal.cli.host.warm.row.platform = NOT APPLICABLE { $binary }: 仅 Linux 的二进制文件不适用于此平台

journal.cli.host.warm.row.signal = CANNOT LOAD { $binary }: 被信号 { $signal } 终止

journal.cli.host.warm.row.spawn = CANNOT LOAD { $binary }: 无法启动 { $path }：{ $error }

journal.cli.host.warm.summary = { $quantity ->
   *[other] 摘要：已运行 { $ran } 项，缺失 { $missing } 项，无法加载 { $cannot_load } 项，缺口 { $gaps } 项，不适用 { $not_applicable } 项。

}

journal.cli.host.warm.unresolved = { $space_2 }未解析的库：{ $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = 已采纳的安装没有 journal 路径

journal.cli.host.windows.service.background.service.is.not.installed = 后台服务未安装

journal.cli.host.windows.service.background.service.stopped = 后台服务已停止

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = 无法更改你的 journal 的后台支持。{ $break_line }运行 "{ $command_solstone_journal_service_status }" 来检查它。{ $break_line }详细信息：{ $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = 无法检查你的 journal 的后台支持。{ $break_line }稍后再试。如果仍然失败，把下面的详细信息放进支持请求。{ $break_line }详细信息：{ $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = 卸载前截止时间超出范围

journal.cli.host.windows.service.cannot.identify.one.running.service.task = 无法确定唯一正在运行的服务计划任务

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = 无法解析任务产物目录

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = 彻底卸载需要已采纳的安装身份

journal.cli.host.windows.service.could.not.clear.prior.update.intent = 无法清除先前的更新意图：{ $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = 无法清除 { $literal_windows } 登录后恢复运行的设置：{ $error }

journal.cli.host.windows.service.could.not.consume.update.intent = 无法移除已处理的更新意图记录：{ $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = 无法查看当前可执行文件：{ $error }

journal.cli.host.windows.service.could.not.load.installation.binding = 无法加载安装绑定：{ $error }

journal.cli.host.windows.service.could.not.locate.owner.base = 无法定位拥有者基目录：{ $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = 无法设置在 { $literal_windows } 登录后恢复运行：{ $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = 无法读取更新意图记录：{ $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = 无法从可执行文件目录解析身份根目录

journal.cli.host.windows.service.could.not.resolve.root.token = 无法解析根令牌：{ $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = 无法解析卸载根目录

journal.cli.host.windows.service.could.not.retrieve.user.sid = 无法取得系统用户 { $literal_sid }：{ $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = 无法写入更新意图记录：{ $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = 直接工作进程的停止请求：{ $termination }；直接工作进程的观测：{ $observed }

journal.cli.host.windows.service.error.invalid.port = error: 无效的端口 '{ $port }'

journal.cli.host.windows.service.installation.identity.census.is.unreadable = 安装身份清单无法读取

journal.cli.host.windows.service.installation.provider.location.is.unavailable = 安装任务产物的目录不可用

journal.cli.host.windows.service.installed.command.contains.invalid.text = 已安装的命令包含无效文本

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = 已安装的计划任务操作与读回的结果不一致

journal.cli.host.windows.service.is.registered.expected = { $registered } 已注册，预期是 { $expected }

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = 它属于 journal 的另一次安装

journal.cli.host.windows.service.it.is.registered.to.another.account = 它注册在另一个账户下

journal.cli.host.windows.service.it.runs.the.journal.at.expected = 它运行的 journal 路径为 { $registered }，预期路径为 { $journal }

journal.cli.host.windows.service.journal = journal：{ $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = journal 路径包含无效文本

journal.cli.host.windows.service.native.process.birth.changed = 原生进程的创建时间已改变

journal.cli.host.windows.service.native.process.birth.is.missing = 缺少原生进程的创建时间

journal.cli.host.windows.service.native.process.pid.is.invalid = 原生进程 PID 无效

journal.cli.host.windows.service.native.windows.directory.is.unavailable = 原生 { $literal_windows } 目录不可用

journal.cli.host.windows.service.no.reason = windows 没有给出原因。

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = 调度器没有返回任务运行实例

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason }；{ $observation }；调度器 RPC 可能已改变状态；需要重新检查

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = 所选 journal 与已保存的安装绑定不一致

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = 服务异常退出；清理是否完成尚未核实

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = 服务转发器准入无效

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = 服务安装检查条件与已保存的绑定不一致

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = 服务就绪记录缺少确切的原生进程身份

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = 服务就绪情况没有已安装的转发器准入

journal.cli.host.windows.service.service.readiness.identity.changed = 服务就绪记录中的进程身份已改变

journal.cli.host.windows.service.service.run.exited.during.admission = 服务实例在准入期间退出

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = 服务调度器实例与其已准入的转发器不一致

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = 服务停止的截止时间已过；清理是否完成尚未核实

journal.cli.host.windows.service.service.task.changed.during.run.admission = 运行准入期间服务计划任务发生了变化

journal.cli.host.windows.service.service.task.changed.during.start = 启动期间服务计划任务发生了变化

journal.cli.host.windows.service.service.task.changed.during.stop = 停止期间服务计划任务发生了变化

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = 记录状态时服务计划任务发生了变化

journal.cli.host.windows.service.service.task.deletion.was.not.observed = 没有观察到服务计划任务被删除

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = 服务计划任务与当前安装绑定不一致

journal.cli.host.windows.service.service.task.instance.changed.during.stop = 停止期间服务计划任务实例发生了变化

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = 保留原生句柄时服务计划任务实例发生了变化

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = 服务计划任务不存在，其转发器清理无法核实

journal.cli.host.windows.service.service.task.is.not.installed = 服务计划任务尚未安装

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = 已停止：你下次登录时，journal 的后台支持会再次启动。

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = 已停止：在你启动它或打开 journal 应用之前，journal 的后台支持保持关闭。

journal.cli.host.windows.service.supervisor.readiness.not.ready = 监督进程就绪情况：尚未就绪

journal.cli.host.windows.service.supervisor.readiness.ready = 监督进程就绪情况：就绪

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRoot 不可用

journal.cli.host.windows.service.task = 计划任务：{ $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = 启动任务控制进程之前，已超过截止时间

journal.cli.host.windows.service.task.control.exchange.failed = 任务控制交换失败：{ $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = 任务控制交换失败：工作进程通道已关闭

journal.cli.host.windows.service.task.control.exchange.timed.out = 任务控制交换超时

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = 任务控制输入超出字节上限

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = 任务控制输出超出字节上限

journal.cli.host.windows.service.task.control.spawn.failed = 任务控制拉起失败：{ $error }

journal.cli.host.windows.service.task.control.stdio.missing = 缺少任务控制的标准流

journal.cli.host.windows.service.task.control.worker.exited = 任务控制工作进程已退出

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = 任务操作返回了不一致的证据

journal.cli.host.windows.service.task.operation.returned.invalid.json = 任务操作返回了无效的 { $literal_json }

journal.cli.host.windows.service.task.request.is.not.a.json.object = 任务请求不是 { $literal_json } 对象

journal.cli.host.windows.service.task.xml.readback.missing = 缺少计划任务 XML 读回

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = 已安装的 solstone.exe 入口程序不可用

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = 已注册的计划任务没有可读的定义

journal.cli.host.windows.service.update.intent.record.is.invalid = 更新意图记录无效

journal.cli.host.windows.service.windows.run.key.was.not.opened = 未能打开 { $literal_windows } 的 Run 注册表项

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = windows 服务动作包含非 Unicode 文本

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = windows 服务动作与完整的已保存绑定不一致

journal.cli.host.windows.service.windows.service.binding.unavailable = windows 服务绑定不可用

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = 用于在 { $literal_windows } 登录后恢复运行的命令超出 Run 注册表项的上限，或路径无效

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = { $literal_windows } 登录后恢复运行的设置操作 { $action } 失败（{ $literal_windows } 错误 { $code }）

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = 从注册表读回的 { $literal_windows } 登录后恢复运行命令与写入内容不一致

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = 你的 journal 没有报告就绪，因此无法确认启动。运行 "{ $command_solstone_journal_service } logs" 查看原因

journal.cli.host.windows.service.your.journal.is.ready = 你的 journal 已就绪

journal.cli.install.archive.binary = 归档文件中缺少 { $binary_name }

journal.cli.install.archive.digest = { $algorithm } 不一致：预期是 { $expected }，实际是 { $actual }

journal.cli.install.archive.download = 下载失败：{ $message }

journal.cli.install.archive.host = 下载主机被拒绝：{ $host }

journal.cli.install.archive.origin = 下载来源 { $host } 不可用：{ $message }

journal.cli.install.archive.path = 归档文件中的条目超出目标目录范围：{ $path }

journal.cli.install.archive.redirect = 下载重定向跳数超出上限：{ $limit }

journal.cli.install.archive.scheme = 不接受下载主机 { $host } 的 URL scheme：{ $scheme }

journal.cli.install.archive.size = { $quantity ->
   *[other] 下载大小不一致：预期是 { $expected } 字节，实际是 { $actual }
}

journal.cli.install.archive.userinfo = 下载 URL 的 authority 不得包含 userinfo：{ $authority }

journal.cli.install.backend.metal = 如果提供了后端，它必须是 "metal"

journal.cli.install.backend.unavailable = 所请求的本地后端在此平台不可用

journal.cli.install.component.packaged = 构建缺陷：此组件随软件包提供，重试也没有用

journal.cli.install.component.unfetched = 构建缺陷：此构建不会下载此组件，重试也没有用

journal.cli.install.coreml.asset.digest = parakeet { $coreml } 资源 { $file } 的摘要不匹配，预期为 { $expected }，实际为 { $found }

journal.cli.install.coreml.asset.incomplete = 语音模型资源不完整

journal.cli.install.coreml.asset.missing = parakeet { $coreml } 资源缺失：{ $file }；用以下命令安装：{ $install_command }

journal.cli.install.coreml.asset.read = 读取 { $file } 失败：{ $error }

journal.cli.install.coreml.asset.size = parakeet { $coreml } 资源 { $file } 的大小不匹配，预期为 { $expected }，实际为 { $found }

journal.cli.install.coreml.attempt.changed = 语音安装尝试已改变。

journal.cli.install.coreml.cache.directory = parakeet { $coreml } 安装完成标记记录的缓存目录（{ $installed }）与配置中的目录（{ $configured }）不一致

journal.cli.install.coreml.catalog.conflict = { $artifact } 目录行的版本互相冲突

journal.cli.install.coreml.catalog.empty = 未找到 { $artifact } 的目录条目

journal.cli.install.coreml.catalog.mismatch = parakeet { $coreml } 目录版本不一致：找到的是 { $found }，预期是 { $expected }

journal.cli.install.coreml.platform = parakeet { $coreml } 仅支持 { $host }，不支持 { $os_name }/{ $arch }

journal.cli.install.coreml.publication.lock = 获取发布锁失败：{ $error }

journal.cli.install.coreml.publish.restore = { $error }；恢复失败：{ $restore }

journal.cli.install.coreml.sentinel.not.ready = parakeet { $coreml } 安装完成标记文件尚未就绪：{ $path }；用以下命令安装：{ $install_command }

journal.cli.install.coreml.sentinel.removed = 现有的安装完成标记文件在发布前被移除

journal.cli.install.cuda.integrity = cuda 运行时完整性检查失败

journal.cli.install.disk.insufficient = 空间不足，无法完成模型下载

journal.cli.install.fingerprint.artifact = { $field } 缺失

journal.cli.install.fingerprint.backend = 缺少后端

journal.cli.install.fingerprint.missing = 缺少尝试指纹

journal.cli.install.fingerprint.runtime = 缺少运行时产物键

journal.cli.install.fit.artifact.local = 本地提供商产物

journal.cli.install.fit.artifact.parakeet = parakeet.cpp 语音模型

journal.cli.install.fit.artifact.rfdetr = rf-detr.cpp 产物

journal.cli.install.fit.check.disk = 磁盘

journal.cli.install.fit.check.gpu = gpu

journal.cli.install.fit.check.platform = 平台

journal.cli.install.fit.check.ram = ram

journal.cli.install.fit.disk.insufficient = 磁盘空间不足，无法完成 { $requirement }（需要 { $required } GB，剩余 { $available } GB）

journal.cli.install.fit.disk.insufficient.named = 磁盘空间不足，无法完成 { $requirement }（需要 { $required } GB，剩余 { $available } GB）：{ $known }

journal.cli.install.fit.disk.insufficient.named.unknown = 磁盘空间不足，无法完成 { $requirement }（需要 { $required } GB，剩余 { $available } GB）：{ $known }；这些项目的下载大小未知：{ $unknown }

journal.cli.install.fit.disk.insufficient.unknown = 磁盘空间不足，无法完成 { $requirement }（需要 { $required } GB，剩余 { $available } GB）；这些项目的下载大小未知：{ $unknown }

journal.cli.install.fit.disk.item.cuda.tarball = CUDA llama-server 压缩包

journal.cli.install.fit.disk.item.gguf.model = GGUF 模型

journal.cli.install.fit.disk.item.llama.tarball = llama-server 压缩包

journal.cli.install.fit.disk.item.mlx.model = MLX 模型

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = parakeet GGUF 模型

journal.cli.install.fit.disk.item.rfdetr.cli = rf-detr 命令行二进制文件

journal.cli.install.fit.disk.item.rfdetr.model = rf-detr GGUF 模型

journal.cli.install.fit.disk.ok = 可用空间 { $available } GB，满足 { $requirement } 所需的 { $required } GB

journal.cli.install.fit.disk.ok.unknown = { $available } GB 可用；{ $requirement } 需要 { $required } GB；这些项目的下载大小未知：{ $unknown }

journal.cli.install.fit.disk.overflow = 可用磁盘空间数值溢出

journal.cli.install.fit.disk.requirement.bundled = 随包资源安装

journal.cli.install.fit.disk.requirement.downloads = 已知的下载

journal.cli.install.fit.disk.unavailable = 无法核实 { $path } 的可用磁盘空间：{ $error }

journal.cli.install.fit.disk.unavailable.unknown = 无法核实 { $path } 的可用磁盘空间：{ $error }；这些项目的下载大小未知：{ $unknown }

journal.cli.install.fit.disk.unsupported = 此平台不支持磁盘空间检查

journal.cli.install.fit.gpu.cuda.memory.unknown = 解析得到的后端是 { $backend }：{ $reason }；GPU 显存未知

journal.cli.install.fit.gpu.cuda.ok = 已选择 CUDA 后端：{ $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = 已选择 CUDA 后端：{ $reason }；模型在你的 GPU 上运行；在这台电脑上，转写在 CPU 上运行

journal.cli.install.fit.gpu.cuda.ok.unified = 已选择 CUDA 后端：{ $reason }；GPU 内存分级依据系统的 MemAvailable

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = 已选择 CUDA 后端：{ $reason }；GPU 内存分级依据系统的 MemAvailable；模型在你的 GPU 上运行；在这台电脑上，转写在 CPU 上运行

journal.cli.install.fit.gpu.cuda.probe.unavailable = NVIDIA GPU 探测不可用；解析得到的后端是 { $backend }：{ $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = GPU { $name } 有 { $available } GB 可用显存；随包提供的本地模型至少需要 6 GB；解析得到的后端是 { $backend }：{ $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = GPU { $name } 有 { $available } GB 可用显存；随包提供的本地模型至少需要 6 GB；解析得到的后端是 { $backend }：{ $reason }；模型在你的 GPU 上运行；在这台电脑上，转写在 CPU 上运行

journal.cli.install.fit.gpu.vulkan.eligible = 已选择 Vulkan GPU：{ $name }；解析得到的后端是 { $backend }：{ $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = 已选择 Vulkan GPU：{ $name }；解析得到的后端是 { $backend }：{ $reason }；模型在你的 GPU 上运行；在这台电脑上，转写在 CPU 上运行

journal.cli.install.fit.gpu.vulkan.memory.unknown = 无法读取 GPU 显存；解析得到的后端是 { $backend }：{ $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = 没有选中硬件 Vulkan GPU；解析得到的后端是 { $backend }：{ $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = Vulkan GPU 探测没有完成；解析得到的后端是 { $backend }：{ $reason }

journal.cli.install.fit.header = { $artifact } 适配检查：{ $overall }

journal.cli.install.fit.platform.embedded.blocked = journal 应用不提供这个本机运行时

journal.cli.install.fit.platform.embedded.ok = 本机运行时已包含在 journal 应用中

journal.cli.install.fit.platform.llama.blocked = 平台 { $key } 没有固定版本的 llama-server 产物

journal.cli.install.fit.platform.llama.ok = 已有固定的 llama-server 产物，平台是 { $key }

journal.cli.install.fit.platform.mlx.blocked = MLX 需要 Apple silicon 上的 macos；实际是 { $os }/{ $arch }

journal.cli.install.fit.platform.mlx.ok = MLX 运行时随 journal 提供

journal.cli.install.fit.platform.parakeet.ok = 已有固定的 parakeet.cpp 语音模型，平台是 { $key }

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp 需要 darwin/arm64、linux/x86_64 或 linux/arm64；实际是 { $os }/{ $arch }

journal.cli.install.fit.platform.rfdetr.ok = 已有固定的 rf-detr.cpp 产物，平台是 { $key }

journal.cli.install.fit.platform.rfdetr.windows.ok = 已签名的 rf-detr.cpp 软件包载荷支持 { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.blocked = llama-server 需要受支持的 windows 架构；实际是 { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.ok = 已签名的 llama-server 软件包载荷支持 windows/{ $arch }

journal.cli.install.fit.ram.insufficient = 可用内存不足，无法运行 { $model }（需要 { $required } GB，当前可用 { $available } GB）

journal.cli.install.fit.ram.ok = 当前可用内存 { $available } GB，满足 { $model } 所需的 { $required } GB

journal.cli.install.fit.ram.unknown = 无法核实供 { $model } 使用的可用内存

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.severity.blocked = 已阻止

journal.cli.install.fit.severity.ok = 正常

journal.cli.install.fit.severity.unknown = 未知

journal.cli.install.fit.severity.warning = 警告

journal.cli.install.hardware.apple.memory = 本地思考至少需要 { $minimum } 内存

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
   *[other] 设备本地 { $vram } 低于最低要求 { $minimum }：{ $available_bytes } 字节
}

journal.cli.install.hardware.memory.unknown = { $vulkan } 探测没有报告内存

journal.cli.install.hardware.no.hardware = 未找到支持 { $vulkan } 的硬件 GPU

journal.cli.install.hardware.probe.required = Windows 上需要 { $vulkan } GPU 探测结果

journal.cli.install.lease.held = { $provider } 安装锁已被占用

journal.cli.install.lease.regular = 安装锁不是普通文件

journal.cli.install.member.cuda.arch = 不受支持的 cuda 架构 { $arch }

journal.cli.install.member.cuda.arch.key = 不受支持的 cuda 架构键 { $artifact_key }

journal.cli.install.member.cuda.missing = 缺少必需的 cuda 成员：{ $name }

journal.cli.install.member.cuda.regular = 必需的 cuda 成员不是普通文件：{ $name }

journal.cli.install.member.link.broken = { $name } 的链接链中有失效链接

journal.cli.install.member.link.cycle = 检测到 { $name } 的链接形成循环

journal.cli.install.member.link.missing = 缺少必需的链接成员：{ $name }

journal.cli.install.member.link.read = 无法读取链接 { $name }：{ $error }

journal.cli.install.member.link.regular = 链接 { $name } 没有解析为普通文件

journal.cli.install.member.link.target = 链接 { $name } 目标不一致：预期是 { $target }，实际是 { $found }

journal.cli.install.member.link.type = 必需的链接成员不是符号链接：{ $name }

journal.cli.install.member.link.unreadable = 无法读取 { $name } 链中的链接

journal.cli.install.member.regular.missing = 缺少必需的普通文件条目：{ $name }

journal.cli.install.member.regular.type = 必需的普通文件条目不是普通文件：{ $name }

journal.cli.install.metal.platform = { $key } 不支持 { $metal } 本地推理

journal.cli.install.mlx.digest.read = 对 { $file } 执行 { $function } 失败：{ $error }

journal.cli.install.mlx.directory.explicit = 明确指定的 { $mlx } 模型目录不存在：{ $path }

journal.cli.install.mlx.directory.invalid = 模型目录不是目录：{ $path }

journal.cli.install.mlx.directory.override = { $env } 指定的目录不存在：{ $path }

journal.cli.install.mlx.directory.read = 无法读取模型目录：{ $error }

journal.cli.install.mlx.directory.unset = { $env } 未设置，或其指向的位置不是目录

journal.cli.install.mlx.entry.read = 读取条目失败：{ $error }

journal.cli.install.mlx.file.digest = { $file } 的 sha256 摘要不匹配：预期为 { $expected }，实际为 { $actual }

journal.cli.install.mlx.file.missing = 缺少必需的文件：{ $file }

journal.cli.install.mlx.file.regular = 不是普通文件：{ $file }

journal.cli.install.mlx.file.size = { $file } 的大小不匹配：预期为 { $expected }，实际为 { $actual }

journal.cli.install.mlx.helper.explicit = 明确指定的 { $mlx } 辅助程序无效或缺失 { $library }：{ $path }

journal.cli.install.mlx.helper.invalid = 辅助程序二进制文件无效：{ $path }

journal.cli.install.mlx.helper.missing = 找不到带有 { $library } 资源套件的 { $helper } 可执行文件

journal.cli.install.mlx.helper.override = { $env } 指定的辅助程序无效，或缺少 { $library }：{ $path }

journal.cli.install.mlx.input.extra = 额外的未校验模型输入：{ $file }

journal.cli.install.mlx.metadata.read = 无法读取 { $file } 的元数据：{ $error }

journal.cli.install.mlx.override.failed = 校验改用的 { $mlx } 配置失败

journal.cli.install.mlx.pins.empty = 固定项列表为空

journal.cli.install.mlx.pins.missing = 没有提供固定项

journal.cli.install.mlx.platform = { $mlx } 需要 { $os }

journal.cli.install.mlx.type.read = 无法读取文件类型：{ $error }

journal.cli.install.pdfium.windows.executable.location = 正在运行的 journal 可执行文件不在软件包的 bin 目录中：{ $path }

journal.cli.install.pdfium.windows.executable.parent = 正在运行的 journal 可执行文件没有所在目录：{ $path }

journal.cli.install.pdfium.windows.executable.read = 无法确定正在运行的 journal 可执行文件：{ $error }

journal.cli.install.pdfium.windows.package.root = 软件包的 bin 目录没有软件包根目录：{ $path }

journal.cli.install.pdfium.windows.payload.refuses = 已签名的 PDF 应用载荷拒绝 { $member }：{ $error }

journal.cli.install.pdfium.windows.payload.verify = 无法校验已签名的 PDF 应用载荷：{ $error }

journal.cli.install.pdfium.windows.runtime = Windows PDF 软件包校验需要 Windows 运行时

journal.cli.install.pin.missing = 没有与 { $key } 对应的固定版本

journal.cli.install.registry.artifact.ambiguous = 目录中有多个匹配的 { $unit } 产物

journal.cli.install.registry.artifact.missing = 目录中没有匹配的 { $unit } 产物

journal.cli.install.registry.platform = 目录中没有平台 { $key } 的映射

journal.cli.install.rfdetr.asset.missing = 缺少 rf-detr 资源：{ $label }

journal.cli.install.rfdetr.binary.missing = 解压后的归档中没有 { $binary }

journal.cli.install.rfdetr.bundled.missing = 缺少随包的 rf-detr 资源：{ $filename }；重新安装 journal 软件包

journal.cli.install.rfdetr.contract.missing = 缺少已编译的 rf-detr 交付接口约定

journal.cli.install.rfdetr.contract.slot = 已编译的 rf-detr 交付接口约定槽位 { $actual } 与 { $expected } 不一致

journal.cli.install.rfdetr.member.mismatch = rf-detr 二进制成员 { $actual } 与 { $expected } 不一致

journal.cli.install.rfdetr.member.outside = rf-detr 二进制文件在解压根目录之外：{ $error }

journal.cli.install.rfdetr.probe.failed = rf-detr 引擎探测失败：{ $result }

journal.cli.install.rfdetr.sha256.mismatch = { $label } 的 sha256 摘要不匹配

journal.cli.install.rfdetr.sidecar.invalid = rf-detr 配套元数据文件无效：{ $path }：{ $error }

journal.cli.install.rfdetr.sidecar.mismatch = rf-detr 配套元数据文件与固定产物不一致

journal.cli.install.rfdetr.sidecar.missing = 缺少 rf-detr 配套元数据文件：{ $path }

journal.cli.install.rfdetr.size.mismatch = { $label } 的大小不匹配：预期为 { $expected }，实际为 { $actual }

journal.cli.install.rfdetr.windows.detect.failed = rfdetr-cli 检测失败

journal.cli.install.rfdetr.windows.executable.location = 正在运行的 journal 可执行文件不在软件包的 bin 目录中：{ $path }

journal.cli.install.rfdetr.windows.executable.parent = 正在运行的 journal 可执行文件没有所在目录

journal.cli.install.rfdetr.windows.executable.read = 无法确定正在运行的 journal 可执行文件：{ $error }

journal.cli.install.rfdetr.windows.package.root = 软件包的 bin 目录没有软件包根目录

journal.cli.install.rfdetr.windows.result.limit = RF-DETR 结果超出字节上限

journal.cli.install.rfdetr.windows.runtime = Windows RF-DETR 软件包校验需要 Windows 运行时

journal.cli.install.rfdetr.windows.verify.failed = Windows RF-DETR 软件包校验失败：{ $error }

journal.cli.install.runtime.unavailable = journal 应用不提供这个本机运行时

journal.cli.install.speech.platform = { $os_name }/{ $arch } 不支持 { $program }

journal.cli.install.staging.binary.parent = 二进制文件没有父目录

journal.cli.install.staging.bundle.occupied = 套件目标已存在：{ $path }

journal.cli.install.staging.target.name = 目标没有文件名

journal.cli.install.staging.target.parent = 目标没有父目录

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = 安装状态冲突：安装进行中出现了另一次尝试

journal.cli.install.status.conflict.illegal.install.status.transition = 安装状态冲突：非法的安装状态转换

journal.cli.install.status.conflict.install.attempt.id.changed = 安装状态冲突：安装尝试 id 已改变

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = 安装状态冲突：安装尝试已不再进行中

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = 安装状态冲突：只有进行中的状态才能推进安装进度

journal.cli.install.status.conflict.install.target.fingerprint.changed = 安装状态冲突：安装目标指纹已改变

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = 安装状态冲突：被中断的尝试 id 不一致

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = 安装状态冲突：中断尝试的目标指纹不一致

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = 安装状态冲突：新的进行中尝试复用了尝试 id

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = 安装状态冲突：非空闲的安装状态需要尝试 id

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = 安装状态冲突：只有进行中的安装才能被中断

journal.cli.install.status.conflict.stale.install.status.revision = 安装状态冲突：安装状态版本已过时

journal.cli.install.status.interrupted = 下载被中断了

journal.cli.install.status.lock = 状态锁错误：{ $error }

journal.cli.install.status.malformed.file = 安装状态格式错误：{ $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = 安装状态格式错误：最初的安装尝试状态必须是进行中

journal.cli.install.status.malformed.invalid.provider = 安装状态格式错误：{ $provider } 的状态无效

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = 安装状态格式错误：owner 必须是对象或 null

journal.cli.install.status.malformed.providers = 安装状态格式错误：提供商安装状态必须是其中之一：[{ $listed }]

journal.cli.install.status.malformed.state = 安装状态格式错误：未知的安装状态：{ $state }

journal.cli.install.terminal.write = 原生安装失败，并且写入状态也失败了

journal.cli.install.windows.digest.absent = 已签名载荷清单未声明 { $path } 的摘要

journal.cli.install.windows.executable.location = 正在运行的 journal 可执行文件不在软件包的 bin 目录中：{ $path }

journal.cli.install.windows.executable.parent = 正在运行的 journal 可执行文件没有所在目录

journal.cli.install.windows.executable.read = 无法确定正在运行的 journal 可执行文件：{ $error }

journal.cli.install.windows.package.root = 软件包的 bin 目录没有软件包根目录

journal.cli.install.windows.package.runtime = Windows 本地思考软件包校验需要 Windows 运行时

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

journal.cli.install.windows.platform = 不受支持的 Windows 平台：{ $key }

journal.cli.install.windows.target.different = 已签名载荷的目标与 { $key } 不一致

journal.cli.install.windows.target.unsupported = 已签名载荷目标不受支持

journal.cli.path.create = 无法创建 journal 目录（{ $source }）：{ $path }：{ $error }

journal.cli.path.home = journal-path 失败：无法确定主目录

journal.cli.path.utf8 = journal-path 失败：配置文件不是有效的 { $encoding }

journal.cli.host.config.overlap = solstone journal config: 被拒绝：{ $target } 与当前 journal 文件夹 { $current } 重叠

journal.cli.host.windows.service.stop.before.switching = 切换到另一个文件夹之前，先停止你的 journal

journal.cli.host.windows.service.switch.config.unreadable = 无法读取已保存的 journal 设置：{ $error }

journal.cli.host.windows.service.switch.folder.missing = 那个 journal 文件夹不存在

journal.cli.host.windows.service.switch.rollback.failed = 无法确认你的 journal 使用哪个文件夹（{ $error }）

journal.cli.host.windows.service.switch.folder.unwritable = windows 不允许你在 { $path } 中保存文件，因此 journal 无法在那里运行。你仍在使用 { $current } 里的 journal。先获取在该文件夹中保存文件的权限，然后重试。

journal.cli.host.windows.service.switch.returned.not.started = { $target } 里的 journal 没有启动，因此你已回到 { $previous } 里的 journal，但它也没有启动。等一分钟，然后启动你的 journal。

journal.cli.host.windows.service.switch.returned.running = { $target } 里的 journal 没有启动，因此你已回到 { $previous } 里的 journal，它正在运行。

journal.cli.host.windows.service.switch.returned.stopped = { $target } 里的 journal 没有启动，因此你已回到 { $previous } 里的 journal。它仍处于停止状态，和切换前一样。

journal.cli.host.windows.service.switch.stayed = 你的 journal 仍设置为 { $target }。如果想切换回 { $previous }，等几分钟再试。

journal.cli.host.windows.service.switch.restart = { $target } 里的 journal 还没有停止运行。切换文件夹前，先重启电脑。

journal.cli.host.windows.service.switch.check.folder = 无法确认是否已从 { $previous } 切换到 { $target }。确认你要用哪个文件夹，再重新选择。如果选不了，联系支持团队。
journal.cli.host.windows.service.switch.changed = 切换过程中，你的 journal 的文件夹设置发生了变化。先确认你要用哪个文件夹，再重试。

journal.cli.host.windows.service.task.profile.unconfirmed = 无法确认已保存的服务计划任务配置

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }应用 { $val_everyday } 或 { $val_everything }（可用时包含卡片）{ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }允许读取卡片文件并建议卡片（除非传入 { $flag_preset } 或 { $opt_tiles }，否则关闭；每次 { $sub_set } 都会替换现有权限）{ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }在使用 { $flag_preset } 或 { $flag_category } 时关闭卡片（使用 { $sub_clear } 移除所有权限）{ $line_break }

journal.cli.host.mcp.permission.set.tiles.only = 已为连接 { $connection } 设置 { $literal_mcp } 卡片权限。

journal.cli.host.mcp.permission.tiles.on = 卡片：开启（读取和建议）

journal.cli.host.mcp.permission.tiles.off = 卡片：关闭

journal.cli.host.mcp.permission.tiles.unreadable = 卡片：无法读取（按关闭处理）

journal.cli.host.mcp.permission.list.tiles.on = 卡片：开启

journal.cli.host.mcp.permission.list.tiles.off = 卡片：关闭

journal.cli.host.mcp.permission.list.tiles.unreadable = 卡片：无法读取

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }卡片：开启（读取和建议）

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }卡片：无法读取

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: 此构建未编译卡片权限

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: 请从 { $values } 中选择一个预设

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: { $flag_preset } 不能与 { $flag_category } 或 { $flag_places_precision } 同时使用

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet } 需要 { $flag_preset } 或至少一个 { $flag_category }

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: error: { $flag_tiles } 和 { $flag_no_tiles } 不能同时使用

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: error: { $flag_no_tiles } 需要 { $flag_preset } 或至少一个 { $flag_category }；使用 { $sub_clear } 移除所有权限

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: error: 请传入 { $flag_preset }、至少一个 { $flag_category } 或 { $flag_tiles }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: error: { $flag } 后需要参数

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: error: 预设必须是有效的 { $term }，且不能为空

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: error: { $flag } 只能给出一次
journal.cli.doctor.task.pace.retry.wait = 思考已多次失败。你的 journal 正在等待几分钟后再重试。
