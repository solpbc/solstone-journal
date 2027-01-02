journal.window.agents.name.tiles.run = Tiles (tiles.run)

journal.window.agents.pair.tiles.authenticate.disambiguated = 装好 solstone 插件后，Tiles (tiles.run) 已经有这个地址。在 Tiles (tiles.run) 的对话里输入 { $command } { $copy_button }

journal.window.agents.pair.tiles.helper = tiles.run 上的本地 AI 助手，和你的 journal 里的卡片是分开的。

journal.window.agents.tiles.disabled = { $agent_name } 无法通过此连接读取卡片文件或提交卡片建议。之前的建议仍保留在卡片视图中。

journal.window.agents.tiles.enabled = 在你关闭此选项之前，{ $agent_name } 可以读取任意卡片中的文件，但无法读取卡片保存的数据。它可以建议你添加新卡片、修改它自己制作的卡片或添加其他卡片的副本。只有你能添加、更新或打开卡片。

journal.window.agents.tiles.heading = 建议的卡片

journal.window.agents.tiles.open.link = 打开卡片

journal.window.agents.tiles.toggle.label = 允许卡片建议

journal.window.agents.tiles.waiting.count = { $quantity ->
    *[other] { $agent_name } 建议了 { $count } 张卡片
}

journal.window.more.tiles.state.counts = { $quantity ->
    *[other] { $count } 张卡片
}

journal.window.more.tiles.state.empty = 还没有

journal.window.more.tiles.state.suggested = { $quantity ->
    *[other] { $count } 张待添加
}

journal.window.more.tiles.state.updates = { $quantity ->
    *[other] { $count } 个更新
}

journal.window.tiles.action.add = 添加卡片

journal.window.tiles.action.cancel = 取消

journal.window.tiles.action.check.update = 检查更新

journal.window.tiles.action.checking.update = 正在检查…

journal.window.tiles.action.close = 关闭

journal.window.tiles.action.copied = 已复制

journal.window.tiles.action.copy.prompt = 复制提示词

journal.window.tiles.action.more.aria = { $name } 的更多操作

journal.window.tiles.action.open = 打开

journal.window.tiles.action.pin = 固定到主页

journal.window.tiles.action.pin.aria = 在 solstone 应用中把 { $name } 固定到主页

journal.window.tiles.action.pinned = 已固定到主页

journal.window.tiles.action.remove = 移除

journal.window.tiles.action.retry = 重试

journal.window.tiles.action.unpin.aria = 在 solstone 应用中把 { $name } 从主页取消固定

journal.window.tiles.action.update.file = 从文件更新

journal.window.tiles.add.address.helper = 粘贴完整的公开卡片地址，例如 at://handle/ing.dasl.masl/...。你的 journal 会获取那个确切的包，且只获取一次。

journal.window.tiles.add.address.invalid = 输入完整的公开卡片地址，例如 at://handle/ing.dasl.masl/...。

journal.window.tiles.add.address.label = 公开卡片地址

journal.window.tiles.add.address.placeholder = at://handle/ing.dasl.masl/...

journal.window.tiles.add.address.submit = 获取并添加

journal.window.tiles.add.address.submitting = 正在获取…

journal.window.tiles.add.duplicate.jump = 显示已有卡片

journal.window.tiles.add.error.heading = 无法添加这张卡片。

journal.window.tiles.add.file.button = 选择 .tile 文件

journal.window.tiles.add.file.drop = 或把 .tile 文件拖到这里。


journal.window.tiles.add.file.missing = 先选择一个 .tile 文件。

journal.window.tiles.add.file.selected = 已选择：{ $filename }（{ $size }）

journal.window.tiles.add.file.submit = 添加卡片

journal.window.tiles.add.file.submitting = 正在添加…

journal.window.tiles.add.file.too.large = 该文件超过 6 MB 上限。选一个更小的 .tile 文件。


journal.window.tiles.add.heading = 添加一张卡片

journal.window.tiles.add.intro = 卡片可以读取你的 journal，但不能更改它；只有你在 solstone 应用中打开卡片时，它才会运行。

journal.window.tiles.add.pin.checkbox = 同时在 solstone 应用中固定到主页

journal.window.tiles.add.receipt = 已添加 { $name }。

journal.window.tiles.add.receipt.pinned = 已添加 { $name }，并在 solstone 应用中把它固定到主页。

journal.window.tiles.add.tab.address = 公开地址

journal.window.tiles.add.tab.file = .tile 文件

journal.window.tiles.add.tabs.aria = 如何添加卡片

journal.window.tiles.added.count = { $quantity ->
    *[other] { $count } 张卡片
}

journal.window.tiles.added.heading = 在你的 journal 中

journal.window.tiles.detail.address = 公开地址：{ $uri }

journal.window.tiles.detail.readonly = 只读。在 solstone 应用中打开后，这张卡片可以读取你的 journal，但不能添加、修改或删除其中的内容。它会保存自己的一小份设置。

journal.window.tiles.detail.version = 版本 { $cid }

journal.window.tiles.empty.body = 让已连接的智能体为你的 journal 做一个视图，从你的设备添加 .tile 文件，或粘贴一个公开卡片地址。

journal.window.tiles.empty.heading = 还没有卡片

journal.window.tiles.heading = 卡片

journal.window.tiles.lede = 从你的 journal 打开一张卡片，或在 solstone 应用里把它固定到主页。

journal.window.tiles.load.error.fallback = 现在无法连接到你的 journal。过一会儿重试。

journal.window.tiles.load.error.heading = 无法加载你的卡片

journal.window.tiles.loading = 正在加载卡片…

journal.window.tiles.origin.agent = 由 { $agent } 制作

journal.window.tiles.origin.atproto.handle = 来自 @{ $handle }

journal.window.tiles.origin.atproto.nohandle = 一张公开卡片

journal.window.tiles.origin.file = 从文件添加

journal.window.tiles.origin.file.named = 从 { $filename } 添加

journal.window.tiles.placeholder.browser.open.mac = 在 solstone 应用中打开

journal.window.tiles.placeholder.offline.body = 现在连不上你的 journal。重新连接后即可打开这张卡片。

journal.window.tiles.placeholder.remove = 移除卡片

journal.window.tiles.placeholder.unavailable.body = solstone 应用刚才无法打开卡片视图。重试，或继续在这里管理这张卡片。

journal.window.tiles.placeholder.unavailable.heading = 现在无法打开 { $name }。

journal.window.tiles.placeholder.unsupported.body = 此设备或应用版本还没有受限的卡片视图。你仍可以在这里固定、更新或移除 { $name }。

journal.window.tiles.placeholder.unsupported.heading = 此设备或应用版本还不能打开卡片。

journal.window.tiles.readonly.banner = 这个 journal 现在是只读的。你可以浏览卡片列表；打开、添加、固定、更新和移除都已关闭。

journal.window.tiles.receipt.opened = 已在 solstone 应用中打开 { $name }。

journal.window.tiles.receipt.pinned = 已在 solstone 应用中把 { $name } 固定到主页。

journal.window.tiles.receipt.unpinned = 已把 { $name } 从主页取消固定。

journal.window.tiles.receipt.up.to.date = { $name } 已是最新版本。

journal.window.tiles.receipt.update.found = 发现了 { $name } 的更新版本。尚未做任何更改。

journal.window.tiles.remove.body = 你的记忆不会被改动。移除 { $name } 会把它从 solstone 应用的主页上拿走，并清除它保存的设置。

journal.window.tiles.remove.confirm = 移除卡片

journal.window.tiles.remove.heading = 移除这张卡片？

journal.window.tiles.remove.keep = 保留卡片

journal.window.tiles.remove.receipt = 已移除 { $name }。你的记忆没有被改动。

journal.window.tiles.standard.note = 卡片基于 Web Tiles 这一开放标准。

journal.window.tiles.starter.heading = 向你的智能体要一张卡片

journal.window.tiles.starter.prompt.people = “帮我做一张卡片，显示我这个月交谈最多的人。”

journal.window.tiles.starter.prompt.places = “帮我做一张卡片，列出我本周去过的地方。”

journal.window.tiles.starter.prompt.sleep = “帮我做一张卡片，把我过去 14 天的睡眠和步行步数并排显示。”

journal.window.tiles.suggested.action.add = 添加

journal.window.tiles.suggested.action.add.pin = 添加并固定

journal.window.tiles.suggested.action.dismiss = 关闭

journal.window.tiles.suggested.count = { $quantity ->
    *[other] { $count } 张待添加
}

journal.window.tiles.suggested.heading = 你的智能体建议的

journal.window.tiles.suggested.meta = 由 { $agent } 建议 · 尚未添加

journal.window.tiles.suggested.note = 卡片可以读取你的 journal，但不能更改它；只有你打开卡片时，它才会运行。智能体不能自己添加或固定卡片。

journal.window.tiles.suggested.receipt.added = 已添加 { $name }。

journal.window.tiles.suggested.receipt.added.pinned = 已添加 { $name }，并在 solstone 应用中把它固定到主页。

journal.window.tiles.suggested.receipt.dismissed = 已关闭建议的卡片。你的 journal 没有被改动。

journal.window.tiles.update.action.apply = 更新

journal.window.tiles.update.action.dismiss = 关闭

journal.window.tiles.update.banner = 有更新的版本。在你更新之前，什么都不会改变。已保存的设置会保留。

journal.window.tiles.update.file.loaded = 已载入 { $name } 的更新版本。准备好后选择更新。

journal.window.tiles.update.meta.agent = 由 { $agent } 提交 · 版本 { $cid }

journal.window.tiles.update.meta.atproto = 新的公开版本 · { $cid }

journal.window.tiles.update.meta.file = 来自文件的新版本 · { $cid }

journal.window.tiles.update.receipt.applied = 已更新 { $name }。已保存的设置仍在。

journal.window.tiles.update.receipt.dismissed = 已关闭 { $name } 的更新版本。

journal.window.tiles.update.wasm.hint = 这个更新版本似乎使用了 WebAssembly，solstone 应用的卡片视图不支持它。

journal.window.tiles.wasm.hint = 似乎使用了 WebAssembly，solstone 应用的卡片视图不支持它。

journal.window.view.tiles.description = 查看、添加和管理你的 journal 中的卡片

journal.window.view.tiles.label = 卡片

journal.window.view.tiles.source = 基于开放标准 Web Tiles
journal.window.tiles.offers.dismissed = 已关闭这条建议。
journal.window.tiles.offers.heading = 可尝试的卡片
journal.window.tiles.offers.note = 卡片可以读取你的 journal，但不能更改它；只有你打开卡片时，它才会运行。
journal.window.tiles.offers.public = 添加时，你的 journal 会下载这张公开卡片。
journal.window.tiles.offers.unavailable = 无法加载可尝试的卡片。

journal.window.tiles.lede.browser = 卡片在 solstone 应用中打开。你可以在这里添加、固定和移除它们。

journal.window.view.tiles.keywords = 卡片, tiles, web tiles, 视图, 应用, dasl

journal.window.tiles.add.file.limits = 内容最多 4 MB，上传最多 6 MB。

journal.window.tiles.suggested.action.add.named = 添加 { $name }

journal.window.tiles.suggested.action.add.pin.named = 添加并固定 { $name }

journal.window.tiles.suggested.action.dismiss.named = 关闭 { $name }

journal.window.tiles.offers.action.restore = 放回

journal.window.tiles.offers.action.restore.named = 放回 { $name }

journal.window.tiles.offers.dismissed.heading = 已关闭

journal.window.tiles.offers.restored = { $name } 已回到“可尝试的卡片”下。
