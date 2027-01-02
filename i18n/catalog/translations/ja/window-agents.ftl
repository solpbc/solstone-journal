journal.setup.journal.aborted = セットアップを停止しました

journal.setup.journal.existing = { $setup }: 非対話モードでは続行できません。{ $path }にすでにジャーナルのデータがあります。{ $line }セットアップは既存のジャーナルを自動で引き継ぎません。{ $paragraph }次のいずれかで再試行してください:{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }対話モードで進める場合:{ $indent }{ $verb }{ $paragraph }すべての手順を見るには、{ $explain }を実行してください。

journal.setup.journal.existing.installer = { $setup }: 非対話モードでは続行できません。{ $path }にすでにジャーナルのデータがあります。{ $line }セットアップは既存のジャーナルを自動で引き継ぎません。{ $paragraph }次のいずれかで再試行してください:{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }対話モードで進める場合:{ $indent }{ $verb }{ $paragraph }いずれかのあと、同じ{ $installer }コマンドをもう一度実行してインストールを完了してください。{ $paragraph }すべての手順を見るには、{ $explain }を実行してください。

journal.setup.journal.path.file = { $path }にディレクトリがある想定でしたが、通常のファイルでした。{ $option }を付けて再実行してください。

journal.setup.login.help = ジャーナルが動いているコンピューターにログインしたあとで自動的に起動します。

journal.setup.login.label = ログイン時にジャーナルを起動

journal.setup.restore.application.key.id = Application Key ID

journal.setup.restore.back = 代わりに新しいジャーナルを開始

journal.setup.restore.choose = バックアップを選択

journal.setup.restore.door = バックアップから復元

journal.setup.restore.explanation = ジャーナルは、選んだバックアップの内容から始まります。

journal.setup.restore.find = バックアップを探す

journal.setup.restore.finding = バックアップを探しています…

journal.setup.restore.heading = ジャーナルの復元

journal.setup.restore.latest = · 最新

journal.setup.restore.none = その保存先にジャーナルのバックアップはありません。

journal.setup.restore.older = 古いバックアップを表示

journal.setup.restore.reason.configuration.unconfirmed = ジャーナルは復元されましたが、バックアップ設定を確認できませんでした。ジャーナルを開いて暗号化バックアップがオンになっていることを確認してください。

journal.setup.restore.reason.integrity.failed = バックアップが整合性チェックに通らず破損している可能性があるため、ジャーナルは使える状態ではありません。代わりに新しいジャーナルを開始するか、{ $support }でヘルプを見てください。

journal.setup.restore.reason.integrity.unverified = ジャーナルはコピーされましたが、その後の確認でバックアップが破損していないことを確認できなかったため、まだ使える状態ではありません。再試行するか、代わりに新しいジャーナルを開始してください。

journal.setup.restore.reason.space = この復元に十分な空き容量がないため、何も変更しませんでした。空き容量を増やしてからもう一度お試しください。

journal.setup.restore.reason.stopped = 復元が途中で停止したため、ジャーナルは使える状態ではありません。再試行するか、代わりに新しいジャーナルを開始してください。

journal.setup.restore.start = ジャーナルを復元

journal.setup.restore.starting = 復元を開始しています…

journal.setup.wrapper.legacy = サービスはまだ{ $path }経由で起動しています

journal.setup.wrapper.legacy.retry = サービスが{ $path }経由で起動したあと、セットアップがそのラッパーを削除します。

journal.setup.wrapper.provision = { $path }に{ $command }ラッパーを用意できませんでした（{ $kind }: { $error }）

journal.setup.wrapper.provision.remedy = ~/.local/binの権限を修正して`solstone journal setup`を再実行するか、ランタイムから直接solstoneを実行してください

journal.setup.wrapper.retire.failed = 以前のバージョンのコマンドラインツールを削除できませんでした: { $error }

journal.setup.wrapper.retry = 次回の実行時にセットアップが再試行します。

journal.window.agents.access.disconnect = 接続を解除

journal.window.agents.access.revoke = 取り消す

journal.window.agents.access.this.device = ジャーナルと同じデバイス上のエージェント

journal.window.agents.access.your.network = 同じネットワークのエージェント

journal.window.agents.accessible.name.can.suggest.corrections = 修正を提案できる

journal.window.agents.accessible.name.connect.an.agent = エージェントを接続

journal.window.agents.accessible.name.how.your.agents.reach.your.journal = エージェントがジャーナルに接続する方法

journal.window.agents.accessible.name.one.request = 1件のリクエスト

journal.window.agents.accessible.name.turn.off.agents.on.your.network = 同じネットワークのエージェントをオフにする

journal.window.agents.accessible.name.what.kinds.of.material = データの種類

journal.window.agents.accessible.name.where.is.this.agent = このエージェントの場所

journal.window.agents.accessible.name.which.agent = どのエージェントか

journal.window.agents.activity.asked.nothing = 検索語や日付は指定されていません。

journal.window.agents.activity.asked.query = 「{ $query }」

journal.window.agents.activity.asked.range = { $day_from }～{ $day_to }

journal.window.agents.activity.asked.since = { $day_from }以降

journal.window.agents.activity.asked.speaker.owner = 自分の発言

journal.window.agents.activity.asked.through = { $day_to }まで

journal.window.agents.activity.counts.none = このリストにリクエストはありません。

journal.window.agents.activity.entry.paused = 一時停止中に{ $agent_name }が{ $tool_name }を試しました

journal.window.agents.activity.entry.paused.with.key = 一時停止中に{ $agent_name }{ $agent_key }が{ $tool_name }を試しました

journal.window.agents.activity.entry.used = { $agent_name }が{ $tool_name }を使いました

journal.window.agents.activity.entry.used.with.key = { $agent_name }{ $agent_key }が{ $tool_name }を使いました

journal.window.agents.activity.filters.waiting = 選択した内容はまだ適用されていません。

journal.window.agents.activity.item.activity = { $name }のアクティビティ

journal.window.agents.activity.item.entity = エンティティ: { $name }

journal.window.agents.activity.item.facet = 分野: { $name }

journal.window.agents.activity.item.memory = 保存した記憶

journal.window.agents.activity.item.other = ジャーナルの項目

journal.window.agents.activity.item.page = ウェブページ

journal.window.agents.activity.item.photo = 写真

journal.window.agents.activity.item.record = ジャーナルの項目

journal.window.agents.activity.item.screen = 画面のテキスト

journal.window.agents.activity.item.summary = 要約

journal.window.agents.activity.item.transcript = 文字起こし

journal.window.agents.activity.item.week = { $day }の週

journal.window.agents.activity.outcome.refused = 拒否

journal.window.agents.activity.outcome.served = 提供済み

journal.window.agents.activity.outcome.stored = 保存済み

journal.window.agents.activity.partial = { $quantity ->
   *[other] この合計は、最新のリクエスト{ $count }件を対象としています。
}

journal.window.agents.activity.reason.audit.unavailable = 監査記録を書き込めませんでした

journal.window.agents.activity.reason.cursor.unavailable = 記憶カーソルの初期化は利用できません

journal.window.agents.activity.reason.different.bytes = 操作識別子が異なるバイト列に紐付いています

journal.window.agents.activity.reason.empty.index = 検索の索引が空です

journal.window.agents.activity.reason.file.unreadable = ジャーナルのファイルを読み取れませんでした

journal.window.agents.activity.reason.index.absent = 検索の索引が存在しません

journal.window.agents.activity.reason.index.locked = 検索の索引がロックされていました

journal.window.agents.activity.reason.index.unreadable = 検索の索引を読み取れませんでした

journal.window.agents.activity.reason.invalid.arguments = エージェントからのリクエストを、ジャーナルが解釈できませんでした。

journal.window.agents.activity.reason.missing.activity.source = この接続には、取引、文字起こし、SNS、メッセージ、glow、画面のテキスト、からだのデータ、メモ、書類、写真のカテゴリがありません

journal.window.agents.activity.reason.missing.entities = この接続にはエンティティのカテゴリがありません

journal.window.agents.activity.reason.missing.facets = この接続には要約のカテゴリがありません

journal.window.agents.activity.reason.missing.search = この接続には、共有の記憶、文字起こし、SNS、メッセージ、glow、取引、自宅、画面のテキスト、からだのデータ、要約、メモ、書類、カレンダー、場所、写真のカテゴリがありません

journal.window.agents.activity.reason.missing.segment = この接続には、スクリーンショット、文字起こし、SNS、メッセージ、glow、取引、自宅、からだのデータ、メモ、書類、カレンダー、写真のカテゴリがありません

journal.window.agents.activity.reason.missing.suggestion = この接続には、要約、エンティティ、文字起こし、からだのデータのカテゴリがありません

journal.window.agents.activity.reason.missing.transcripts = この接続には文字起こしのカテゴリがありません

journal.window.agents.activity.reason.missing.week = この接続には文字起こしと要約のカテゴリがありません

journal.window.agents.activity.reason.no.read = この接続には読み取り権限がありません

journal.window.agents.activity.reason.not.indexed = リクエストされたデータは索引化されていません

journal.window.agents.activity.reason.operation.conflict = このIDの操作はすでに別の引数で処理されています

journal.window.agents.activity.reason.original.encoding = 記憶の元データが有効なUTF-8ではありません

journal.window.agents.activity.reason.original.unconfirmed = 渡す前に記憶の元データを再確認できませんでした

journal.window.agents.activity.reason.outside.permission = リクエストはこの接続の権限の範囲外でした

journal.window.agents.activity.reason.outside.scope = リクエストが指定したカテゴリまたは分野はこの接続の権限の範囲外です

journal.window.agents.activity.reason.paused = 一時停止中だったため、何も読まれず保存もされませんでした。

journal.window.agents.activity.reason.permission.changed = 応答の準備中にこの接続の権限が変わりました

journal.window.agents.activity.reason.person.or.activity = 人やアクティビティで絞り込むには要約の権限が必要です

journal.window.agents.activity.reason.read.audio.media = この接続には音声を含める権限が必要です

journal.window.agents.activity.reason.read.body = この接続にはからだのデータを読む権限がありません

journal.window.agents.activity.reason.read.calendar = この接続にはカレンダーを読む権限がありません

journal.window.agents.activity.reason.read.documents = この接続には書類を読む権限がありません

journal.window.agents.activity.reason.read.entities = この接続にはエンティティを読む権限がありません

journal.window.agents.activity.reason.read.facets = この接続には要約を読む権限がありません

journal.window.agents.activity.reason.read.home = この接続は自宅のできごとを読めません。

journal.window.agents.activity.reason.read.messages = この接続にはメッセージを読む権限がありません

journal.window.agents.activity.reason.read.notes = この接続にはメモを読む権限がありません

journal.window.agents.activity.reason.read.photos = この接続には写真を読む権限がありません

journal.window.agents.activity.reason.read.places = この接続には場所を読む権限がありません

journal.window.agents.activity.reason.read.profile.pics = この接続にはプロフィール写真を読む権限がありません

journal.window.agents.activity.reason.read.screen.text = この接続には画面のテキストを読む権限がありません

journal.window.agents.activity.reason.read.screenshots = この接続にはスクリーンショットを含める権限が必要です

journal.window.agents.activity.reason.read.shared = この接続には共有の記憶を読む権限がありません

journal.window.agents.activity.reason.read.social = この接続にはSNSを読む権限がありません

journal.window.agents.activity.reason.read.transcripts = この接続には文字起こしを読む権限がありません

journal.window.agents.activity.reason.read.womens.health = この接続には月経周期と妊娠を読む権限がありません

journal.window.agents.activity.reason.receipt.unconfirmed = 記憶の控えの準備を確認できませんでした。同じ操作を再試行してください

journal.window.agents.activity.reason.record.read = 記憶の項目を読み取れませんでした

journal.window.agents.activity.reason.record.validation = 記憶の項目が検証に通りませんでした

journal.window.agents.activity.reason.reference.missing = エージェントが求めたものをジャーナルが見つけられなかったか、このエージェントにはそれを読む権限がありません。

journal.window.agents.activity.reason.reservation.publication = 記憶の確保を反映できませんでした

journal.window.agents.activity.reason.response.preparation = 記憶の応答を準備できませんでした

journal.window.agents.activity.reason.response.serialization = 記憶の応答をシリアライズできませんでした

journal.window.agents.activity.reason.unenforceable = この接続に保存された権限をこのビルドでは適用できませんでした

journal.window.agents.activity.reason.week.whole = この接続で週や日付範囲を読むには、ジャーナル全体へのアクセスが必要です。

journal.window.agents.activity.reason.whole.place = 場所で絞り込むにはジャーナル全体へのアクセスが必要です

journal.window.agents.activity.released.count = { $quantity ->
   *[other] { $count }件を渡しました
}

journal.window.agents.activity.released.more = { $quantity ->
   *[other] ほか{ $count }件を表示
}

journal.window.agents.activity.released.partial = このリストは途中で切り詰められているため、表示されているものより多くを渡しています。

journal.window.agents.activity.summary.count.partial = { $quantity ->
   *[other] { $count }件以上
}

journal.window.agents.activity.tally.deleted = { $quantity ->
   *[other] 元のファイル削除済み{ $number_start }{ $count }{ $number_end }件
}

journal.window.agents.activity.tally.empty = { $quantity ->
   *[other] 一致なし{ $number_start }{ $count }{ $number_end }件
}

journal.window.agents.activity.tally.error = { $quantity ->
   *[other] 完了できず{ $number_start }{ $count }{ $number_end }件
}

journal.window.agents.activity.tally.refused = { $quantity ->
   *[other] 拒否{ $number_start }{ $count }{ $number_end }件
}

journal.window.agents.activity.tally.replayed = { $quantity ->
   *[other] すでに保存済み{ $number_start }{ $count }{ $number_end }件
}

journal.window.agents.activity.tally.served = { $quantity ->
   *[other] 提供済み{ $number_start }{ $count }{ $number_end }件
}

journal.window.agents.activity.tally.stored = { $quantity ->
   *[other] 保存{ $number_start }{ $count }{ $number_end }件
}

journal.window.agents.activity.tally.uncertain = { $quantity ->
   *[other] 結果不明{ $number_start }{ $count }{ $number_end }件
}

journal.window.agents.activity.technical.note = ジャーナルに残っているリクエストと結果です。

journal.window.agents.activity.tool.edit.tile = タイルの提案

journal.window.agents.activity.tool.fetch = ジャーナル項目の読み取り

journal.window.agents.activity.tool.get.activity.sources = アクティビティのソース読み取り

journal.window.agents.activity.tool.get.entity = 人またはトピックの読み取り

journal.window.agents.activity.tool.get.transcript = 文字起こしの読み取り

journal.window.agents.activity.tool.get.week = 週の概要

journal.window.agents.activity.tool.list.activities = アクティビティ一覧

journal.window.agents.activity.tool.list.entities = 人とトピックの一覧

journal.window.agents.activity.tool.list.facets = 分野一覧

journal.window.agents.activity.tool.list.transcripts = 文字起こし一覧

journal.window.agents.activity.tool.read.resource = メディアの読み取り

journal.window.agents.activity.tool.read.tiles = タイルファイルの読み取り

journal.window.agents.activity.tool.recall.memory = エージェントのメモ検索

journal.window.agents.activity.tool.save.memory = エージェントのメモ保存

journal.window.agents.activity.tool.search = ジャーナル検索

journal.window.agents.activity.tool.suggest.correction = 修正の提案

journal.window.agents.agent.gone = そのエージェントはもう接続されていません。

journal.window.agents.button.label.apply = 適用

journal.window.agents.button.label.bring.my.address.back = アドレスを戻す

journal.window.agents.button.label.change.permissions = 権限を変更

journal.window.agents.button.label.change.what.it.may.see = 見せる範囲を変更

journal.window.agents.button.label.check = 確認

journal.window.agents.button.label.check.again = もう一度確認

journal.window.agents.button.label.close = 閉じる

journal.window.agents.button.label.connect.an.agent = エージェントを接続

journal.window.agents.button.label.copy = コピー

journal.window.agents.button.label.delete = 削除

journal.window.agents.button.label.dismiss = 閉じる

journal.window.agents.button.label.done = 完了

journal.window.agents.button.label.keep.it.on = オンのままにする

journal.window.agents.button.label.make.a.new.code = 新しいコードを作成

journal.window.agents.button.label.make.a.pairing.code = ペアリングコードを作成

journal.window.agents.button.label.next = 次へ

journal.window.agents.button.label.not.now = 今はしない

journal.window.agents.button.label.remove = 外す

journal.window.agents.button.label.rename = 名前を変更

journal.window.agents.button.label.replace.certificate.registration = 証明書の登録を置き換える

journal.window.agents.button.label.save = 保存

journal.window.agents.button.label.see.all = すべて表示

journal.window.agents.button.label.see.all.its.activity = アクティビティをすべて表示

journal.window.agents.button.label.see.recent.requests = 最近のリクエストを表示

journal.window.agents.button.label.set.it.up = セットアップ

journal.window.agents.button.label.set.up.solstone.me = solstone.meをセットアップ →

journal.window.agents.button.label.show.all = すべて表示

journal.window.agents.button.label.show.older = 古いものを表示

journal.window.agents.button.label.trust.it.again = もう一度信頼

journal.window.agents.button.label.try.again = 再試行

journal.window.agents.button.label.turn.it.on = オンにする

journal.window.agents.button.label.turn.off = オフにする

journal.window.agents.button.label.turn.off.solstone.me = solstone.meをオフにする

journal.window.agents.byo.dns.address.mismatch.detail = { $slot1 }{ $slot2 }この名前が指すアドレス: { $resolved_addresses }。サーバー用のAレコードを、{ $relay_address }を指すもの1つだけにし、ほかのAレコードやAAAAレコードは置かないでください。DNSプロバイダーがこの名前でプロキシやCDNを提供している場合は、オフにしてください。

journal.window.agents.byo.dns.address.nonpublic.also = この名前はインターネット上にない{ $addresses }も指しています。そのレコードを削除してください。その種のレコードがあると、Claudeは接続しません。

journal.window.agents.byo.dns.address.nonpublic.also.unknown = この名前はインターネット上にないアドレスも指しています。そのレコードを削除してください。その種のレコードがあると、Claudeは接続しません。

journal.window.agents.byo.dns.address.nonpublic.only = この名前はインターネット上にない{ $addresses }を指しています。そのレコードを削除してください。その種のレコードがあると、Claudeは接続しません。

journal.window.agents.byo.dns.address.nonpublic.only.unknown = この名前はインターネット上にないアドレスを指しています。そのレコードを削除してください。その種のレコードがあると、Claudeは接続しません。

journal.window.agents.byo.dns.caa.applies.to.domain = { $slot1 }{ $slot2 }{ $slot3 }{ $slot4 }{ $slot5 }{ $domain }に適用されるCAAレコードが、ここに表示されているものと一致しません。上位ドメインではなく{ $domain }自体にここに表示されているレコードを追加し、{ $domain }にあるほかのCAAレコードは削除してください。すでに設定されている場合は、もう一度コピーしてください。

journal.window.agents.byo.dns.copy.caa.missing.caa.record.not.found.yet.dns = CAAレコードはまだ見つかりません。DNSの変更には数分かかることがあります。

journal.window.agents.byo.dns.copy.cname.this.name.is.a.cname.replace = この名前はCNAMEです。サーバーを指すAレコードに置き換えてください。

journal.window.agents.byo.dns.copy.lookup.error.your.journal.couldn.t.check.dns = 先ほどDNSを確認できませんでした。もう一度試みます。

journal.window.agents.byo.dns.copy.lookup.timeout.the.dns.check.took.too.long = DNSの確認に時間がかかりすぎました。もう一度試みます。

journal.window.agents.byo.dns.copy.no.address.no.a.record.found.yet.dns = Aレコードはまだ見つかりません。DNSの変更には数分かかることがあります。

journal.window.agents.byo.dns.copy.unchecked.not.checked.yet = まだ確認していません

journal.window.agents.byo.host.agent.address = どこからでもエージェントが{ $agent_endpoint }でジャーナルに接続できます。

journal.window.agents.byo.host.enabling = { $domain }をオンにしています

journal.window.agents.byo.host.ready = { $domain }の準備ができました。

journal.window.agents.byo.off.action = ドメインをオフにする

journal.window.agents.byo.off.receipt = ドメインはオフです。エージェントのペアリングと設定は残っています。

journal.window.agents.byo.off.receipt.undo = もう一度オンにする

journal.window.agents.byo.off.scope.note = オフにすると、もう一度オンにするまで自分のドメイン経由のエージェントは停止します。ペアリング、ドメインの設定、エージェントが保存した記憶は残ります。

journal.window.agents.byo.outside.copy.outside.not.ready.your.journal.doesn.t.have.its = ジャーナルにはまだ証明書がありません。

journal.window.agents.byo.outside.copy.outside.ok.your.address.reaches.your.journal.through = アドレスはサーバー経由でジャーナルに接続できています。この確認はジャーナルが動いているコンピューターから行うため、エージェントがまだ接続できない場合は、サーバーのファイアウォールを確認してください。

journal.window.agents.byo.outside.copy.outside.unreachable.your.address.doesn.t.reach.your = アドレスはまだジャーナルに接続できていません。サーバーとプロバイダーのファイアウォールでポート443が開いていることを確認してください。

journal.window.agents.byo.outside.copy.outside.wrong.certificate.something.else.answered.at.your.address = アドレスで応答したのはジャーナルではなく別のものです。Aレコードがサーバーを指していることと、手前にプロキシやCDNがないことを確認してください。

journal.window.agents.byo.relay.copy.relay.auth.refused.your.server.didn.t.accept.your = サーバーがジャーナルのログインを受け付けませんでした。サーバーでもう一度コマンドを貼り付けてください。

journal.window.agents.byo.relay.copy.relay.connecting.connecting.to.your.server = サーバーに接続しています…

journal.window.agents.byo.relay.copy.relay.forward.refused.your.server.didn.t.let.your = サーバーがジャーナルによるポート443の使用を許可しませんでした。ほかのプログラムがそのポートを使っているか、コマンドが完了しなかった可能性があります。

journal.window.agents.byo.relay.copy.relay.host.key.your.server.s.identity.changed.since = ジャーナルが最後に接続したときから、サーバーのアイデンティティが変わりました。サーバーを再構築した場合は、「もう一度信頼」を選んでください。そうでない場合は、アドレスが今もそのサーバーのものであることを確認してください。

journal.window.agents.byo.relay.copy.relay.not.configured.save.your.server.s.address.first = 先にサーバーのアドレスを保存してください。

journal.window.agents.byo.relay.copy.relay.ok.connected.to.your.server = サーバーに接続しました。

journal.window.agents.byo.relay.unreachable.address = ジャーナルはサーバー（{ $server_address }）に接続できません。アドレスが正しいことと、サーバーがSSHを受け付けていることを確認してください。

journal.window.agents.byo.relay.unreachable.unknown = ジャーナルはそのアドレスのサーバーに接続できません。アドレスが正しいことと、サーバーがSSHを受け付けていることを確認してください。

journal.window.agents.byo.unconnected = エージェントを接続して見せる範囲を選ぶまで、エージェントは何も読みません。

journal.window.agents.column.heading.type = 種類

journal.window.agents.column.heading.value = 値

journal.window.agents.connection.activity.detail.complete = { $quantity ->
   *[other] 今週のリクエストは{ $count }件です。
}

journal.window.agents.connection.activity.detail.complete.last = { $quantity ->
   *[other] 今週のリクエストは{ $count }件です。最後は{ $last_request }でした。
}

journal.window.agents.connection.activity.detail.partial = { $quantity ->
   *[other] 今週のリクエストは{ $count }件以上です。
}

journal.window.agents.connection.activity.detail.partial.last = { $quantity ->
   *[other] 今週のリクエストは{ $count }件以上です。見つかった中で最も新しいものは{ $last_request }でした。
}

journal.window.agents.connection.activity.key.complete = { $quantity ->
   *[other] 自分で作成したキー · 今週のリクエスト{ $count }件
}

journal.window.agents.connection.activity.key.complete.last = { $quantity ->
   *[other] 自分で作成したキー · 今週のリクエスト{ $count }件 · 最後: { $last_request }
}

journal.window.agents.connection.activity.key.partial = { $quantity ->
   *[other] 自分で作成したキー · 今週のリクエスト{ $count }件以上
}

journal.window.agents.connection.activity.key.partial.last = { $quantity ->
   *[other] 自分で作成したキー · 今週のリクエスト{ $count }件以上 · 見つかった中で最新: { $last_request }
}

journal.window.agents.connection.activity.row.complete = { $quantity ->
   *[other] 今週のリクエスト{ $count }件
}

journal.window.agents.connection.activity.row.complete.last = { $quantity ->
   *[other] 今週のリクエスト{ $count }件 · 最後: { $last_request }
}

journal.window.agents.connection.activity.row.partial = { $quantity ->
   *[other] 今週のリクエスト{ $count }件以上
}

journal.window.agents.connection.activity.row.partial.last = { $quantity ->
   *[other] 今週のリクエスト{ $count }件以上 · 見つかった中で最新: { $last_request }
}

journal.window.agents.connection.again.action = { $agent_name }をもう一度接続

journal.window.agents.connection.again.instructions = { $agent_name }をセットアップし直すか、別のデバイスへ移動しましたか？ ここからもう一度接続すると、記憶と見せる範囲を保ったまま同じエージェントとして使えます。新しい接続ができると、今接続されているものは使えなくなります。

journal.window.agents.connection.agents.on.this.device.and.through = ジャーナルが動いているコンピューター上のエージェントと、solstone.me経由のエージェントは動き続けます。

journal.window.agents.connection.agents.on.this.device.keep.working = ジャーナルが動いているコンピューター上のエージェントは動き続けます。

journal.window.agents.connection.agents.through.solstone.me.keep.working = solstone.me経由のエージェントは動き続けます。

journal.window.agents.connection.disconnect.agent.confirmation = このエージェントの接続を解除しますか？ すでに読んだものは、エージェント側に残ります。アクティビティと記憶はジャーナルに残ります。

journal.window.agents.connection.domain = 自分のドメイン

journal.window.agents.connection.former.heading = { $agent_name }の接続を解除しました。

journal.window.agents.connection.journals.computer = ジャーナルが動いているコンピューター

journal.window.agents.connection.label.unnamed = 接続済みのエージェント

journal.window.agents.connection.memory.again.instructions = ここからもう一度接続すると、{ $agent_name }がこれらの記憶をもう一度見つけられるようになります。接続するときに見せる範囲を選んでください。

journal.window.agents.connection.network = 同じネットワーク

journal.window.agents.connection.pause.attempts.detail = { $quantity ->
   *[other] その後{ $count }回試みました。直近は{ $attempted_at }です。
}

journal.window.agents.connection.pause.attempts.summary = { $quantity ->
   *[other] その後{ $count }回試行、最新: { $attempted_at }
}

journal.window.agents.connection.pause.description = { $agent_name }は記憶と見せる範囲を保ったまま接続された状態ですが、再開するまでジャーナルを読むことも記憶を使うこともできません。

journal.window.agents.connection.pause.named = { $agent_name }を一時停止

journal.window.agents.connection.paused.disconnect.instead = { $agent_name }を使っていない場合は、再開せずに接続を解除してください。

journal.window.agents.connection.permissions.heading = { $agent_name }に見せる範囲

journal.window.agents.connection.permissions.heading.all = { $agent_name }の権限

journal.window.agents.connection.permissions.revoked = { $agent_name }は次のリクエストからアクセスできなくなります。すでに読んだものは、エージェント側に残ります。アクティビティと記憶はジャーナルに残ります。

journal.window.agents.connection.replay.disconnected.route = { $route ->
    [local] 接続を維持するためのトークンが2回使われたため、ジャーナルはジャーナルが動いているコンピューター上の{ $agent_name }の接続を解除しました。新しいペアリングコードでもう一度接続してください。
    [lan] 接続を維持するためのトークンが2回使われたため、ジャーナルは同じネットワークの{ $agent_name }の接続を解除しました。新しいペアリングコードでもう一度接続してください。
    [relay] 接続を維持するためのトークンが2回使われたため、ジャーナルはsolstone.me経由の{ $agent_name }の接続を解除しました。新しいペアリングコードでもう一度接続してください。
    [byo] 接続を維持するためのトークンが2回使われたため、ジャーナルは自分のドメインの{ $agent_name }の接続を解除しました。新しいペアリングコードでもう一度接続してください。
   *[other] 接続を維持するためのトークンが2回使われたため、ジャーナルは{ $agent_name }の接続を解除しました。新しいペアリングコードでもう一度接続してください。
}

journal.window.agents.connection.request.more.count = { $quantity ->
   *[other] ほか{ $count }件。
}

journal.window.agents.connection.request.tool = { $tool_name }を使用

journal.window.agents.connection.request.waiting = まだありません。ジャーナルで見つかることを{ $agent_name }に質問すると、届いたリクエストがここに表示されます。

journal.window.agents.connection.resume.named = { $agent_name }を再開

journal.window.agents.connection.revoke.key.confirmation = このキーを取り消しますか？ このキーを使ってすでに読まれたものは、エージェント側に残ります。アクティビティと記憶はジャーナルに残ります。

journal.window.agents.connection.route = { $route ->
    [local] ジャーナルが動いているデバイス上で接続します。
    [lan] 同じネットワーク上で接続します。
    [relay] solstone.me経由で接続します。
    [byo] 自分のドメイン経由で接続します。
   *[other] 接続します。
}

journal.window.agents.connection.solstone.me.address.returned = solstone.meのアドレス{ $address }が{ $returned_at }にこのジャーナルへ戻りました。心当たりがない場合は、サービスポータルからサポートに連絡してください。エージェントがジャーナルに接続できない場合は、新しいペアリングコードでもう一度接続してください。

journal.window.agents.connection.status.accessible.name = { $agent_name }は接続済み

journal.window.agents.connection.status.again.heading = { $agent_name }をもう一度接続しました。

journal.window.agents.connection.status.again.heading.with.key = { $agent_name }{ $agent_key }をもう一度接続しました。

journal.window.agents.connection.status.heading = { $agent_name }は接続済みです。

journal.window.agents.connection.the.ones.you.connected.this.way = この方法で接続したエージェントと見せる範囲は、再びオンにするときまで残っています。

journal.window.agents.connection.this.device = このデバイス

journal.window.agents.connection.to.bring.it.back.with.its = 記憶ごと戻すには、以前のエージェントからもう一度接続してください。

journal.window.agents.connection.unreadable.support = ジャーナルはエージェント設定を読み取れないため、読み取れるようになるまでエージェントはどれもジャーナルを使えません。接続済みのエージェントと見せる範囲は変わりません。しばらくしてから再試行し、続く場合は{ $support_link }。

journal.window.agents.disclosure.label.about.these.addresses = これらのアドレスについて

journal.window.agents.disclosure.label.about.this.address = このアドレスについて

journal.window.agents.disclosure.label.certificate.fingerprint = 証明書のフィンガープリント

journal.window.agents.disclosure.label.forward.port.yourself.instead = 代わりに自分でポート443を転送する

journal.window.agents.disclosure.label.how.this.is.protected = 保護の仕組み

journal.window.agents.disclosure.label.let.an.agent.on.your.network = 同じネットワークのエージェントがこれらのアドレスを検証できるようにする

journal.window.agents.disclosure.label.your.server.and.dns.records = サーバーとDNSレコード

journal.window.agents.disclosure.label.your.server.uses.another.ssh.port = サーバーが別のSSHポートを使っている場合

journal.window.agents.error.local.network.closed = ジャーナルは、同じネットワークのデバイスからの接続を受け付けていません。「同じネットワークのエージェント」をオンにする前に、ジャーナルが動いているコンピューターでローカルネットワークアクセスを開いてください。

journal.window.agents.field.label.agent = エージェント

journal.window.agents.field.label.from = 開始日

journal.window.agents.field.label.how.it.ended = 結果

journal.window.agents.field.label.ssh.port = SSHポート

journal.window.agents.field.label.to = 終了日

journal.window.agents.field.label.what.it.did = 実行した内容

journal.window.agents.field.label.which.part.of.your.journal = ジャーナルのどの部分か

journal.window.agents.field.label.your.journal.s.address = ジャーナルのアドレス

journal.window.agents.field.label.your.server.s.ipv4.address = サーバーのIPv4アドレス

journal.window.agents.ideas.heading = { $agent_name }に質問するアイデア

journal.window.agents.ideas.lead = ジャーナルに入っている内容と、{ $agent_name }に見せる範囲に基づいています。

journal.window.agents.ideas.prompt.chapter = ジャーナルの先週分を、引用と各日へのリンクを付けて短い章にまとめてください。

journal.window.agents.ideas.prompt.entities = ジャーナルにある人やプロジェクトと、それぞれについて残っている情報を教えてください。

journal.window.agents.ideas.prompt.people.circles = 今年いちばん一緒に時間を過ごした人を、つながりごとにグループ分けして、一緒に過ごした日付とともにまとめてください。

journal.window.agents.ideas.prompt.photos = 今年の写真を、それぞれ短い一文を添えて日ごとの一覧シートにしてください。

journal.window.agents.ideas.prompt.places.list = 今年行った場所と旅行を一覧にしてください。

journal.window.agents.ideas.prompt.places.map = 今年過ごした場所と旅行先を地図にしてください。

journal.window.agents.ideas.prompt.today = 最近どんなことを話しましたか？ どの人やトピックが出てきましたか？

journal.window.agents.ideas.uses.entities = 使用: エンティティ

journal.window.agents.ideas.uses.entities.summaries.transcripts = 使用: エンティティ、要約、文字起こし

journal.window.agents.ideas.uses.photos = 使用: 写真

journal.window.agents.ideas.uses.places = 使用: 場所

journal.window.agents.ideas.uses.transcripts = 使用: 文字起こし

journal.window.agents.ideas.uses.transcripts.summaries = 使用: 文字起こし、要約

journal.window.agents.label.full.url = 完全なURL

journal.window.agents.label.short.address = solstone.meのアドレス

journal.window.agents.lan.invalid.paired.closed = ジャーナルの設定ファイルにこの項目の解釈できない値があるため、オフのままになっています。その値を置き換えるには、ジャーナルが動いているコンピューターでローカルネットワークアクセスを開いてからオンにするか、そのコンピューター上でオンにしてください。

journal.window.agents.lan.off.paired.closed = Wi-FiやVPN上のほかのデバイスのエージェントからジャーナルに接続できるようにするには、先にジャーナルが動いているコンピューターでローカルネットワークアクセスを開いてください。

journal.window.agents.lan.on.confirm.action = Wi-FiまたはVPNで開く

journal.window.agents.lan.on.confirm.body = オンにすると、ペアリング済みのデバイスがWi-FiまたはVPNで接続できるように、ネットワーク設定のローカルネットワークアクセスも開きます。エージェントの接続には引き続きペアリングコードが必要です。

journal.window.agents.lan.on.confirm.cancel = オフのままにする

journal.window.agents.lan.on.confirm.title = Wi-FiまたはVPNでのエージェント接続を許可しますか？

journal.window.agents.lane.byo = 自分のドメイン

journal.window.agents.lane.local.addresses.closed = 同じネットワーク上のジャーナルのアドレスは、今開いていません。

journal.window.agents.lane.local.also.reachable = 同じネットワークのエージェントもジャーナルに接続できます。

journal.window.agents.lane.local.reaches.directly = ジャーナルが動いているコンピューター上のエージェントはジャーナルに直接接続します。

journal.window.agents.lane.local.reaches.directly.default = デフォルトです。

journal.window.agents.lane.own = 自分で用意

journal.window.agents.link.label.continue.to.approve = 承認へ進む →

journal.window.agents.link.label.download.the.public.ca.certificate = 公開CA証明書をダウンロード →

journal.window.agents.link.label.manage.solstone.me.in.the.services = サービスポータルでsolstone.meを管理 →

journal.window.agents.link.label.open.the.services.portal = サービスポータルを開く

journal.window.agents.link.label.recent.activity = 最近のアクティビティ →

journal.window.agents.link.label.see.what.it.tried = 試みた内容を表示

journal.window.agents.link.label.tell.support = サポートに連絡 ↗

journal.window.agents.local.address.taken = オンですが、ほかのプログラムがこのアドレスを使っています

journal.window.agents.local.addresses.one.taken = オンですが、ほかのプログラムがジャーナルのアドレスの1つを使っています

journal.window.agents.local.taken.address.warning = ジャーナルが動いているコンピューター上のほかのプログラムが{ $address }を使っています。そのアドレスを使うエージェントはジャーナルではなく、そこにあるものへ接続します。同じコンピューター上の別のアカウントのジャーナルか、ジャーナルを装ったプログラムの可能性があります。これが解消するまで、{ $address }から開いたページでペアリングコードを入力しないでください。開いている場合は閉じてください。

journal.window.agents.local.taken.addresses.warning = { $quantity ->
   *[other] ジャーナルが動いているコンピューター上のほかのプログラムがこれらのアドレスを使っています。そのアドレスを使うエージェントはジャーナルではなく、そこにあるものへ接続します。同じコンピューター上の別のアカウントのジャーナルか、ジャーナルを装ったプログラムの可能性があります。これが解消するまで、{ $addresses }から開いたページでペアリングコードを入力しないでください。開いている場合は閉じてください。
}

journal.window.agents.me.off.confirm.action = solstone.meをオフにする

journal.window.agents.me.off.confirm.body = ジャーナルが動いているコンピューター、Wi-FiやVPN、または自分のドメインのエージェントは動き続けます。solstone.me経由でジャーナルに接続するエージェントは接続できなくなり、ジャーナルには何も変更がありません。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.agents.me.off.receipt = solstone.meはオフです。アドレスとエージェントのペアリングは残っています。

journal.window.agents.me.pairing.cue = 新しいエージェントを接続するには、先に「エージェントを接続」から1回限りのペアリングコードを作成する必要があります。

journal.window.agents.memories.agent.heading = { $agent_name }の記憶

journal.window.agents.memories.empty.key = このキーからの記憶はジャーナルにありません。

journal.window.agents.memories.empty.pairing = このペアリングからの記憶はジャーナルにありません。

journal.window.agents.memory.agent.disconnected.lead = { $agent_name }はもう接続されていません。その記憶は削除するまでジャーナルに残ります。ジャーナルは内容を検証しません。

journal.window.agents.memory.agent.disconnected.lead.marked = { $agent_name }{ $agent_key }はもう接続されていません。その記憶は削除するまでジャーナルに残ります。ジャーナルは内容を検証しません。

journal.window.agents.memory.agent.saved.lead = { $agent_name }自身の言葉で保存した内容です。ジャーナルは書かれたまま残し、内容を検証しません。

journal.window.agents.memory.disconnected.count = { $quantity ->
   *[other] 接続解除済み · 記憶{ $count }件
}

journal.window.agents.memory.disconnected.count.latest = { $quantity ->
   *[other] 接続解除済み · 記憶{ $count }件 · 最新: { $day }
}

journal.window.agents.memory.label.count = { $quantity ->
   *[other] { $count }件の記憶
}

journal.window.agents.memory.recall.count = { $quantity ->
   *[other] このエージェントは、{ $count }件の記憶をもう一度見つけられます。
}

journal.window.agents.memory.receipt.erase.failed = その記憶を消去できませんでした

journal.window.agents.memory.receipt.erase.when = { $when ->
    [today] 復元しない限り、今日消去されます。
    [tomorrow] 復元しない限り、明日消去されます。
   *[date] 復元しない限り、{ $erase_day }に消去されます。
}

journal.window.agents.memory.receipt.erased = ジャーナルから記憶を消去しました

journal.window.agents.memory.receipt.recovered = 記憶を復元しました

journal.window.agents.memory.receipt.recovery.failed = その記憶を復元できませんでした

journal.window.agents.memory.see.all.count = { $quantity ->
   *[other] { $count }件すべてを表示
}

journal.window.agents.message.changing.your.journal.s.address.disconnects = ジャーナルのアドレスを変更すると、古いアドレスでペアリングしたエージェントの接続が解除されます。続けますか？

journal.window.agents.message.it.may.already.be.back.in = すでにジャーナルに戻っている可能性があります。再読み込みして確認してください。

journal.window.agents.message.it.may.already.be.erased.reload = すでに消去されている可能性があります。再読み込みして確認してください。

journal.window.agents.message.it.may.already.be.in.the = すでにゴミ箱に入っている可能性があります。再読み込みして確認してください。

journal.window.agents.message.it.s.back.in.your.journal = ジャーナルに戻りました。

journal.window.agents.message.it.s.in.the.trash.you = ゴミ箱にあります。そこから再試行できます。

journal.window.agents.message.it.s.still.in.the.trash = まだゴミ箱にあります。そこから再試行できます。

journal.window.agents.message.it.s.still.in.your.journal = まだジャーナルにあります。

journal.window.agents.message.name.this.key = このキーに名前を付ける

journal.window.agents.message.remove.your.journal.s.address.agents = ジャーナルのアドレスを外しますか？ 同じアドレスをもう一度追加しても、そのアドレスでペアリングしていたエージェントはアクセスできなくなります。

journal.window.agents.message.replace.this.journal.s.certificate.registration = このジャーナルの証明書の登録を置き換えますか？ 公開経路はオフになり、もう一度オンにする前に新しいCAAレコードを公開する必要があります。

journal.window.agents.move.byo.connect.named = { $agent_name }を自分のドメインで接続

journal.window.agents.move.byo.detail = それぞれを自分のドメインで接続して古いコネクターを外し、その後solstone.meをオフにしてください。オンの間、今solstone.meの名前を管理している{ $slot1 }とCloudflareは、原理上はそのアドレスでジャーナルになりすませます。{ $slot2 }はそうしません。

journal.window.agents.move.byo.relay.agents.count = { $quantity ->
   *[other] solstone.meもオンになっています。{ $agents }件のエージェントがsolstone.me経由で接続しています: { $agent_names }。
}

journal.window.agents.name.tiles.run = Tiles (tiles.run)

journal.window.agents.network.certificate.agent.variables = Claude Codeの起動時は、{ $claude_variable }にそのファイルを設定してください。Codex CLIの場合は、{ $codex_variable }に設定してください。TLS検証はオンのままにしてください。これらの設定は、このアドレスを必要とするエージェントにのみ使ってください。そのエージェントはジャーナルのCAが署名したあらゆる証明書を信頼します。これらの設定によってブラウザがそのCAを信頼するわけではありません。ジャーナルが動いているコンピューターのネットワークアドレスが変わった場合は、新しいアドレスを使ってください。新しい証明書にも同じCAが署名します。

journal.window.agents.notice.connected.body = 自分で接続した場合は、何もする必要はありません。心当たりがない場合は、エージェント画面で接続を解除してください。

journal.window.agents.notice.connected.named.title = 「{ $agent_name }」がジャーナルに接続できるようになりました

journal.window.agents.notice.connected.unnamed.title = 新しいエージェントがジャーナルに接続できるようになりました

journal.window.agents.offered.busy = solstone.meをオンにするリクエストはすでに進行中です。完了するか、終わるのを待ってからもう一度お試しください。

journal.window.agents.operation.busy = 処理はすでに実行中です

journal.window.agents.option.label.all.agents = すべてのエージェント

journal.window.agents.option.label.any.tool = すべてのツール

journal.window.agents.option.label.any.way = すべての結果

journal.window.agents.option.label.only.facets.you.choose = 選んだ分野のみ

journal.window.agents.option.label.your.whole.journal = ジャーナル全体

journal.window.agents.own.minimized.note = 同じコンピューター上にあるローカルのエージェントは直接接続できます。

journal.window.agents.page.heading.agents = エージェント

journal.window.agents.pair.again.check.agent = そのページでコードを入力し、{ $agent_name }の名前が表示されていることを確認して接続してください。

journal.window.agents.pair.again.check.agent.mark = そのページでコードを入力し、{ $agent_name }{ $agent_key }の名前が表示されていることを確認して接続してください。

journal.window.agents.pair.again.heading = { $agent_name }をもう一度接続

journal.window.agents.pair.again.heading.marked = { $agent_name }{ $agent_key }をもう一度接続

journal.window.agents.pair.again.keeps.memories = 記憶は残ります。

journal.window.agents.pair.again.replaces.current = 記憶と見せる範囲は残ります。これが接続されると、今接続されているものは使えなくなります。

journal.window.agents.pair.browser.check.prefix = ブラウザでジャーナルのページが開きます。続ける前に、アドレスが{ $address }で始まっていることを確認してください。

journal.window.agents.pair.chatgpt.add.server = chatgpt.comで{ $plugins_start }プラグイン{ $plugins_end }を開き、{ $add_start }追加{ $add_end } › { $custom_server_start }カスタム MCP サーバーを追加{ $custom_server_end }を選んでアドレスを貼り付け、{ $authorization_start }OAuth{ $authorization_end }を選択してから{ $create_plugin_start }プラグインとして作成{ $create_plugin_end }を選びます。

journal.window.agents.pair.chatgpt.availability = ChatGPTデスクトップアプリの設定で追加したMCPサーバーは、Codexでのみ動作します。

journal.window.agents.pair.chatgpt.plugin.setup = chatgpt.comで{ $plugins_start }プラグイン{ $plugins_end }を開き、{ $solstone_start }solstone{ $solstone_end }を見つけて{ $setup_start }Set up solstone{ $setup_end }を選びます。任意の名前と説明を入力します（両方必須）。サーバーURLを求められたら、{ $address_start }address{ $address_end }欄にsolstone.meのアドレスを貼り付けて続け、接続します。

journal.window.agents.pair.chatgpt.short.address.label = solstone.meのアドレス（ChatGPTのsolstoneプラグイン用）

journal.window.agents.pair.claude.code.configure = { $command } { $copy_button }を実行し、Claude Codeで{ $menu_command }と入力して{ $server }を選び、認証してください。

journal.window.agents.pair.code.copy.label = ペアリングコードをコピー

journal.window.agents.pair.code.expiry.clock = 1回限り有効です。有効期限: { $expiry_time }。

journal.window.agents.pair.code.expiry.expired = このコードは期限切れです。

journal.window.agents.pair.code.expiry.minutes = { $quantity ->
   *[other] 1回限り有効 · あと{ $count }分で期限切れ。
}

journal.window.agents.pair.code.expiry.under.minute = 1回限り有効 · 1分未満で期限切れ。

journal.window.agents.pair.code.making = ペアリングコードを作成しています…

journal.window.agents.pair.code.scope.private.link = このコードはsolstone.me経由でのみ使えます。

journal.window.agents.pair.code.scope.this.device = このコードはジャーナルが動いているデバイス上のエージェントにのみ使えます。

journal.window.agents.pair.code.scope.your.domain = このコードは自分のドメインでのみ使えます。

journal.window.agents.pair.code.scope.your.network = このコードは同じネットワークのエージェントにのみ使えます。

journal.window.agents.pair.codex.configure = { $command } { $copy_button }を実行してから、{ $login_command } { $copy_login_button }を実行します

journal.window.agents.pair.gemini.cli.configure = { $command } { $copy_button }を実行し、Gemini CLIで{ $login_command }と入力してください。

journal.window.agents.pair.grok.build.configure = { $command } { $copy_button }を実行し、Grok Buildで{ $menu_command }と入力して{ $server }を選び、{ $login_key }を押して認証してください。

journal.window.agents.pair.needs.local = Tiles (tiles.run)はジャーナルが動いているコンピューター上で接続します。先に「ジャーナルと同じデバイス上のエージェント」をオンにしてください。

journal.window.agents.pair.needs.relay = { $agent_name }はウェブから接続するため、先にsolstone.me（または自分のドメイン）をオンにしてください。

journal.window.agents.pair.open.code.for.route = { $route ->
    [local] 有効なコードはジャーナルが動いているデバイス用です。このエージェント用に新しく作成してください。有効なコードは新しいものに置き換わります。
    [relay] 有効なコードはsolstone.me用です。このエージェント用に新しく作成してください。有効なコードは新しいものに置き換わります。
    [lan] 有効なコードは同じネットワーク用です。このエージェント用に新しく作成してください。有効なコードは新しいものに置き換わります。
    [byo] 有効なコードは自分のドメイン用です。このエージェント用に新しく作成してください。有効なコードは新しいものに置き換わります。
   *[other] 有効なコードは別のアドレス用です。このエージェント用に新しく作成してください。有効なコードは新しいものに置き換わります。
}

journal.window.agents.pair.pick.agent.first = 上でエージェントを選ぶと、ペアリングコードとセットアップ手順が表示されます。

journal.window.agents.pair.relay.turning.on = solstone.meはまだオンにしている途中です。準備ができたらここに戻ってください。

journal.window.agents.pair.route.label = 接続経路

journal.window.agents.pair.tiles.authenticate = solstoneプラグインをインストール済みなら、Tilesはすでにアドレスを知っています。Tilesのチャットで{ $command } { $copy_button }と入力してください

journal.window.agents.pair.tiles.authenticate.disambiguated = solstoneプラグインをインストール済みなら、Tiles (tiles.run)はすでにアドレスを知っています。Tiles (tiles.run)のチャットで{ $command } { $copy_button }と入力してください

journal.window.agents.pair.tiles.helper = tiles.runのローカルAIアシスタントです（ジャーナル内のタイルとは別です）。

journal.window.agents.pair.which.agent = どのエージェントを接続しますか？

journal.window.agents.paused.by.idle.details = { $slot1 }{ $slot2 }{ $slot3 }30日間ジャーナルを使わなかったため、{ $agent_name }は{ $pause_day }に一時停止されました。

journal.window.agents.paused.by.owner.details = { $slot1 }{ $slot2 }{ $slot3 }{ $pause_day }に自分で{ $agent_name }を一時停止しました。

journal.window.agents.permission.changes.apply = 変更は次のリクエストから適用されます。

journal.window.agents.permission.facet.many = { $slot1 }{ $slot2 }{ $slot3 }{ $categories }（選択した{ $count }個の分野）

journal.window.agents.permission.facet.one = { $slot1 }{ $slot2 }{ $slot3 }{ $categories }（選択した{ $count }個の分野）

journal.window.agents.permission.facets.choose = このエージェントに見せる分野を選択

journal.window.agents.permission.kind.audio.media.description = このエージェントは、ジャーナルにまだ録音がある場合に、文字起こしから音声クリップを要求できます。文字起こしの権限も必要です。

journal.window.agents.permission.kind.audio.media.label = 音声を含める

journal.window.agents.permission.kind.body.description = Apple Health、Oura、Stravaなどのアプリやデバイスからインポートした測定値、睡眠、ワークアウト、マインドフルネスセッション、および食事や症状など自分で入力したもの。それぞれの値と付けたメモも含みます。

journal.window.agents.permission.kind.body.label = からだのデータ

journal.window.agents.permission.kind.calendar.description = 接続またはインポートしたカレンダーの予定。

journal.window.agents.permission.kind.calendar.label = カレンダー

journal.window.agents.permission.kind.documents.description = PDFやWordファイルなど、インポートした書類のテキスト。

journal.window.agents.permission.kind.documents.label = 書類

journal.window.agents.permission.kind.entities.description = ジャーナルにある人、場所、プロジェクト、およびそれらについて残っている情報。

journal.window.agents.permission.kind.entities.label = エンティティ

journal.window.agents.permission.kind.facets.description = 分野の説明、アクティビティ、分野のイベント、およびジャーナル内のほかの種類から作られた要約。元の詳細を読むには、それぞれの権限が必要です。

journal.window.agents.permission.kind.facets.label = 要約

journal.window.agents.permission.kind.glows.description = glowで話した言葉、入力した考え、カメラフレームの説明。元の音声とカメラフレームは含まれません。glowがオフでも、glowをもとにする要約とエンティティはそれぞれの権限に従います。

journal.window.agents.permission.kind.glows.label = glow

journal.window.agents.permission.kind.home.description = Home Assistantの到着、出発、名前を付けた区域、ドア、ロック、ドアベル、アラーム、電源の変化。

journal.window.agents.permission.kind.home.label = 自宅

journal.window.agents.permission.kind.messages.description = インポートしたチャットやAIチャットで書いて送った言葉、残すことにしたメール、およびそれらから取り出した詳細。メールの添付ファイルは名前のみ含まれ、中身は含まれません。話したものか書いたものかジャーナルが判別できない会話を読むには、文字起こしとメッセージの両方が必要です。

journal.window.agents.permission.kind.messages.label = メッセージ

journal.window.agents.permission.kind.notes.description = インポートしたメモ、ハイライト、ほかのエージェントが保存したメモ。

journal.window.agents.permission.kind.notes.label = メモ

journal.window.agents.permission.kind.photos.description = インポートした写真（画像と、そこに写っているものについてジャーナルが書いた説明の両方）。

journal.window.agents.permission.kind.photos.label = 写真

journal.window.agents.permission.kind.places.description = ジャーナルの位置情報の履歴にある場所と時刻（選んだ詳細度で渡します）。非表示にした場所は含まれません。

journal.window.agents.permission.kind.places.label = 場所

journal.window.agents.permission.kind.profile.pics.description = ジャーナルが人ごとに表示する写真。エンティティの権限も必要です。

journal.window.agents.permission.kind.profile.pics.label = プロフィール写真

journal.window.agents.permission.kind.screen.text.description = 画面とターミナルのテキストと要約（利用可能な場合は時刻付き）。表示されていたテキストにはパスワードやほかの秘密情報が含まれる場合があります。画面の説明から除外したものも、そのテキストからは削除されません。

journal.window.agents.permission.kind.screen.text.label = 画面のテキスト

journal.window.agents.permission.kind.screenshots.description = このエージェントはスクリーンショットを見られ、ジャーナルに画面収録がまだ残っている場合は、特定の場面の画面画像を要求できます。

journal.window.agents.permission.kind.screenshots.label = スクリーンショットを含める

journal.window.agents.permission.kind.shared.description = このエージェントが特定の分野のみ読める場合でも、いずれかのスペースでほかの人から共有された体験。

journal.window.agents.permission.kind.shared.label = 共有の記憶

journal.window.agents.permission.kind.social.description = Bluesky、Facebook、LinkedInなど追加したSNSの投稿、記事、画像、添付ファイル、コメント、リアクション、つながっている人、プロフィール詳細、その他のアクティビティ。非公開だったものや、あとから追加するSNSも含まれます。チャットはメッセージ、予定はカレンダーの権限に含まれます。

journal.window.agents.permission.kind.social.label = SNS

journal.window.agents.permission.kind.transaction.rows.description = 金額と通貨を含みます。加盟店の座標は場所の設定に従います。

journal.window.agents.permission.kind.transaction.rows.label = 取引の生データの行

journal.window.agents.permission.kind.transactions.description = 金額を含めない取引の要約。

journal.window.agents.permission.kind.transactions.label = 取引

journal.window.agents.permission.kind.transcripts.description = 声に出して話された言葉、それらから取り出した詳細、および会議アプリが一緒に残しているメモ。

journal.window.agents.permission.kind.transcripts.label = 文字起こし

journal.window.agents.permission.kind.womens.health.description = からだのデータのソースから得た月経周期、妊娠のしやすさ、妊娠、および関連する項目。からだのデータの権限も必要です。

journal.window.agents.permission.kind.womens.health.label = 月経周期と妊娠

journal.window.agents.permission.places.precision.approx.description = 正確な座標の代わりに、場所の名前、時刻、約1 km四方のマス目。

journal.window.agents.permission.places.precision.approx.label = ~1 km四方のエリア

journal.window.agents.permission.places.precision.full.description = 場所、訪問、位置の読み取りから得られる、場所の名前、時刻、正確な座標。

journal.window.agents.permission.places.precision.full.label = 正確な位置

journal.window.agents.permission.places.precision.heading = 場所をオンにしているときの位置の詳細度

journal.window.agents.permission.places.precision.names.description = 場所の名前、エリア名、時刻。座標やマス目は含まれません。

journal.window.agents.permission.places.precision.names.label = 名前のみ

journal.window.agents.permission.places.summary = { $label }（{ $precision }）

journal.window.agents.permission.presets.label = クイックプリセット

journal.window.agents.permission.summary.audio = 音声

journal.window.agents.permission.summary.screen.with.screenshots = { $label }（スクリーンショット付き）

journal.window.agents.permission.summary.screenshots = スクリーンショット

journal.window.agents.permission.summary.transcripts.with.audio = { $label }（音声付き）

journal.window.agents.permission.summary.with.tiles = { $read } · { $tiles }

journal.window.agents.permission.unsaved.count = { $quantity ->
   *[other] { $count }件の変更がまだ保存されていません
}

journal.window.agents.permission.whole.journal.categories = { $slot1 }ジャーナル全体にわたる{ $categories }

journal.window.agents.section.heading.connect.an.agent = エージェントを接続

journal.window.agents.section.heading.connect.it.again = もう一度接続

journal.window.agents.section.heading.earlier.agents = 以前のエージェント

journal.window.agents.section.heading.its.activity = アクティビティ

journal.window.agents.section.heading.its.memories = 記憶

journal.window.agents.section.heading.no.agents.connected.yet = エージェントはまだ接続されていません

journal.window.agents.section.heading.nothing.matches.these.filters = これらのフィルターに一致するものはありません。

journal.window.agents.section.heading.pause = 一時停止

journal.window.agents.section.heading.paused = 一時停止中

journal.window.agents.section.heading.suggestions = 提案

journal.window.agents.section.heading.turn.off.agents.on.this.device = ジャーナルが動いているコンピューター上のエージェントをオフにしますか？

journal.window.agents.section.heading.turn.off.agents.on.your.network = 同じネットワークのエージェントをオフにしますか？

journal.window.agents.section.heading.turn.off.solstone.me = solstone.meをオフにしますか？

journal.window.agents.section.heading.what = 内容

journal.window.agents.section.heading.what.happened = 起きたこと

journal.window.agents.section.heading.what.it.asked = 質問した内容

journal.window.agents.section.heading.what.it.has.asked.for = リクエストした内容

journal.window.agents.section.heading.what.was.released = 渡した内容

journal.window.agents.section.heading.your.agents = 使っているエージェント

journal.window.agents.service.account.changed = { $slot1 }ではこのアドレスがジャーナルの別のコピーに紐付いているため、ここではオフのままになっています。これはジャーナルを復元または再セットアップしたときに起きます。ここへ戻すと、もう一方のコピーではこのアドレスを使わなくなります。

journal.window.agents.service.address.not.ready = { $slot1 }のアドレスはまだ準備できていません。ジャーナルが自動で再試行を続けます。

journal.window.agents.service.address.refused = { $slot1 }はこのジャーナルのリクエストを解釈できませんでした。ジャーナルをアップデートすると解決する場合があります。ジャーナルが自動で再試行を続けます。

journal.window.agents.service.bootstrap.failed = ジャーナルはコンピューター上にある情報から{ $slot1 }のアドレスをセットアップできませんでした。通常、待つだけでは解決せず修正が必要です。ジャーナルのログにどの手順で失敗したかが残っています: { $slot2 }を実行してください。

journal.window.agents.service.certificate.wait = 認証局の現在の発行上限に達しています。ジャーナルは順番待ちで、自動で再試行します。操作は不要です。準備ができたらここに表示されます。

journal.window.agents.service.not.accepted = { $slot1 }はこのジャーナルのリクエストを受け付けませんでした。まだこのジャーナルで{ $slot1 }を許可していない場合は、{ $slot1 }を一度オフにしてからもう一度オンにしてください。ジャーナルが自動で再試行を続けます。

journal.window.agents.service.not.accepted.address.kept = { $slot1 }はこのジャーナルのリクエストを受け付けませんでした。まだこのジャーナルで{ $slot1 }を許可していない場合は、{ $slot1 }を一度オフにしてからもう一度オンにしてください。アドレスは残り、ジャーナルが自動で再試行を続けます。

journal.window.agents.service.offline = ジャーナルは今オフラインです。オンラインに戻ると、エージェントが接続できるようになります

journal.window.agents.service.retrying = ジャーナルは自動で再試行を続けます

journal.window.agents.service.services.unavailable = ジャーナルが動いているコンピューターから{ $slot1 }に接続できませんでした。サービスが再起動するときに再試行します

journal.window.agents.service.subscription = { $slot1 }はまだオンではありません。ジャーナルが自動で再試行を続けます。サービスポータルでオンにする手続きを完了してください。

journal.window.agents.service.subscription.address.kept = アドレスは残っています。{ $slot1 }はまだオンではありません。ジャーナルが自動で再試行を続けます。サービスポータルでオンにする手続きを完了してください。

journal.window.agents.service.update.required = { $slot1 }には新しいバージョンのジャーナルが必要です。ジャーナルが動いているコンピューターでアップデートすると、アドレスは自動でオンになります。

journal.window.agents.status.coming.later = 今後対応予定

journal.window.agents.status.couldnt.open = 開けませんでした

journal.window.agents.status.needs.attention = 要確認

journal.window.agents.status.needs.setup = 要セットアップ

journal.window.agents.status.next.check.at = 次回の確認: { $check_time }。

journal.window.agents.status.not.available = 利用不可

journal.window.agents.status.not.on = まだオンではありません

journal.window.agents.status.not.on.variant2 = オンではありません

journal.window.agents.status.not.running = 実行していません

journal.window.agents.status.not.set.up = 未セットアップ

journal.window.agents.status.off = オフ

journal.window.agents.status.offline = オフライン

journal.window.agents.status.on = オン

journal.window.agents.status.opening = 開いています

journal.window.agents.status.ready.here = ここで使えます

journal.window.agents.status.remote.lan.port = ジャーナルが動いているコンピューター上のほかのプログラムが、ネットワークアドレスの1つを使っています。

journal.window.agents.status.remote.local.and.me = ジャーナルが動いているコンピューター上のエージェントと、どこからでもsolstone.me経由で接続するエージェントが、ジャーナルに接続できます。

journal.window.agents.status.remote.local.down = ジャーナルが動いているコンピューター上のエージェントは、今ジャーナルに接続できません。

journal.window.agents.status.remote.local.me.offline = ジャーナルが動いているコンピューター上のエージェントがジャーナルに接続できます。solstone.meは今ジャーナルに接続できていません。

journal.window.agents.status.remote.local.me.stopped = ジャーナルが動いているコンピューター上のエージェントがジャーナルに接続できます。solstone.meは動作していません。

journal.window.agents.status.remote.local.only = ジャーナルが動いているコンピューター上のエージェントがジャーナルに接続できます。

journal.window.agents.status.remote.local.port = ジャーナルが動いているコンピューター上のほかのプログラムが、エージェント向けのアドレスを使っています。

journal.window.agents.status.reopening = 開き直しています

journal.window.agents.status.setting.up = セットアップ中

journal.window.agents.status.text.activity = アクティビティ

journal.window.agents.status.text.activity.could.not.be.read = アクティビティを読み取れませんでした

journal.window.agents.status.text.agents.could.not.open = エージェントを開けませんでした。

journal.window.agents.status.text.an.earlier.agent = 以前のエージェント

journal.window.agents.status.text.checking = 確認しています…

journal.window.agents.status.text.couldn.t.finish.turning.on.solstone = solstone.meをオンにする処理を完了できませんでした。もう一度お試しください。

journal.window.agents.status.text.couldn.t.start.turning.on.solstone = solstone.meをオンにする処理を開始できませんでした。もう一度お試しください。

journal.window.agents.status.text.enter.your.journal.s.address.first = 先にジャーナルのアドレスを入力してください

journal.window.agents.status.text.nothing.was.released.the.request.was = 何も渡しませんでした。リクエストは許可されましたが、範囲内に一致するものがありませんでした。

journal.window.agents.status.text.off = オフ

journal.window.agents.status.text.off.until.your.journal.s.settings = ジャーナルの設定が直るまでオフ

journal.window.agents.status.text.on = オン

journal.window.agents.status.text.on.but.it.isn.t.working = オンですが、動作していません

journal.window.agents.status.text.on.but.solstone.me.didn.t = オンですが、solstone.meがこのジャーナルを受け付けませんでした

journal.window.agents.status.text.on.but.something.else.has.the = オンですが、ほかのプログラムがこのアドレスを使っています

journal.window.agents.status.text.on.but.this.device.isn.t = オンですが、ジャーナルが動いているコンピューターはジャーナルが使えるネットワークに接続していません

journal.window.agents.status.text.on.but.your.journal.can.t = オンですが、ジャーナルがコンピューターのアドレスを読み取れません

journal.window.agents.status.text.on.but.your.journal.couldn.t = オンですが、ジャーナルがアドレスを開けませんでした

journal.window.agents.status.text.on.but.your.journal.s.certificate = オンですが、ジャーナルの証明書が準備できていません

journal.window.agents.status.text.on.certificate.renewal.overdue = オンですが、証明書の更新期限を過ぎています

journal.window.agents.status.text.on.here.but.solstone.me.isn = ここではオンですが、solstone.meがオンではありません

journal.window.agents.status.text.on.not.reachable.right.now = オンですが、今は接続できません

journal.window.agents.status.text.on.not.reaching.it.right.now = オンですが、今は接続できていません

journal.window.agents.status.text.on.not.running.right.now = オンですが、今は実行していません

journal.window.agents.status.text.on.reachable.from.anywhere = オン（どこからでも接続可能）

journal.window.agents.status.text.on.reopening.your.journal.s.addresses = オン（ジャーナルのアドレスを開き直しています）

journal.window.agents.status.text.setting.up = セットアップ中

journal.window.agents.status.text.solstone.me.isn.t.on.yet = solstone.meはまだオンではありません。サービスポータルでオンにする手続きを完了してから、ここでもう一度オンにしてください。

journal.window.agents.status.text.solstone.me.isn.t.reachable.right = solstone.meに今は接続できません。ジャーナルは自動で再試行を続けます。

journal.window.agents.status.text.solstone.me.isn.t.working.on = solstone.meはこのジャーナルでは動作していません。

journal.window.agents.status.text.solstone.me.ties.your.address.to = solstone.meではこのアドレスがジャーナルの別のコピーに紐付いているため、ここではオフのままになっています。

journal.window.agents.status.text.that.change.did.not.finish = その変更は完了しませんでした

journal.window.agents.status.text.the.journal.did.not.return.its = ジャーナルはエージェントの状態を返しませんでした。

journal.window.agents.status.text.the.request.was.recorded.but.its = リクエストは残っていますが、結果は確認されていません。

journal.window.agents.status.text.the.request.was.recorded.but.its.variant2 = リクエストは残っていますが、結果は確認されていません。記憶の保存がすでに完了している可能性があります。

journal.window.agents.status.text.turning.on = オンにしています

journal.window.agents.status.text.what.your.agents.asked.and.how = エージェントが質問した内容と各リクエストの結果。ジャーナルに残っています。渡した内容のコピーはここにはなく、各項目から参照できます。

journal.window.agents.status.text.your.journal.can.t.read.its = ジャーナルが設定を読み取れません

journal.window.agents.status.turning.on = オンにしています

journal.window.agents.suggestions.agent.disabled = { $slot1 }{ $agent_name }には提案がオフであると伝えてあります。すでに待機中の提案は、確認するまで残ります。

journal.window.agents.suggestions.agent.enabled = { $slot1 }{ $agent_name }はジャーナルに誤りがあるときに修正を提案できます。承認するまで何も変更されません。

journal.window.agents.suggestions.waiting.count = { $quantity ->
   *[other] { $agent_name }からの提案が{ $count }件待機中です
}

journal.window.agents.tiles.disabled = { $agent_name }はこの接続からタイルファイルを読んだりタイルを提案したりできません。以前の提案はタイル画面に残ります。

journal.window.agents.tiles.enabled = オフにするまで、{ $agent_name }はどのタイルのファイルも読めますが、タイルが保存する内容は読めません。新しいタイル、自身のタイルへの変更、ほかのタイルのコピーを提案できます。タイルを追加したり、更新したり、開いたりできるのは自分だけです。

journal.window.agents.tiles.heading = 提案されたタイル

journal.window.agents.tiles.open.link = タイルを開く

journal.window.agents.tiles.permission.description = どのタイルのファイルも読み取り、タイル画面で確認できるよう新しいタイルや更新を提案できます。タイルが保存する内容は読めません。タイルを追加または更新できるのは自分だけです。

journal.window.agents.tiles.permission.heading = タイル

journal.window.agents.tiles.permission.label = タイルの読み取りと提案

journal.window.agents.tiles.permission.summary = タイルの読み取りと提案

journal.window.agents.tiles.permission.unreadable = 現在、タイルの権限を読み取れません。もう一度読み取れるまでタイルへのアクセスはオフのままです。

journal.window.agents.tiles.toggle.label = タイルの提案を許可

journal.window.agents.tiles.waiting.count = { $quantity ->
   *[other] { $agent_name }が{ $count }個のタイルを提案しました
}

journal.window.agents.title.couldn.t.move.that.to.the = ゴミ箱へ移動できませんでした

journal.window.agents.title.delete.this.memory = この記憶を削除しますか？

journal.window.agents.title.erase.this.memory.now = この記憶を今すぐ消去しますか？

journal.window.agents.title.moved.to.the.trash = ゴミ箱へ移動しました

journal.window.agents.title.your.journal.didn.t.answer = ジャーナルから応答がありませんでした

journal.window.agents.trash.copy.agent.read.anything.an.agent.already.read.stays = エージェントがすでに読んだものは、そのエージェント側に残ります。

journal.window.agents.trash.copy.back.back = 戻る

journal.window.agents.trash.copy.cancel.cancel = キャンセル

journal.window.agents.trash.copy.erase.now.erase.now = 今すぐ消去

journal.window.agents.trash.copy.move.to.trash.move.to.trash = ゴミ箱へ移動

journal.window.agents.trash.copy.open.trash.open.trash = ゴミ箱を開く

journal.window.agents.trash.copy.reach.it.leaves.your.journal.now.and = 今すぐジャーナルからなくなり、復元できません。

journal.window.agents.trash.copy.reach.it.leaves.your.journal.now.and.variant2 = 今すぐジャーナルからゴミ箱へ移動し、その後消去されます。それまでは復元できます。

journal.window.agents.trash.copy.recover.recover = 復元

journal.window.agents.trash.copy.stays.summaries.made.from.it.elsewhere.in = ジャーナル内のほかの場所でこれをもとに作られた要約は消去されず、まだこれについて書かれている場合があります。

journal.window.agents.trash.copy.stays.summaries.made.from.it.elsewhere.in.variant2 = ジャーナル内のほかの場所でこれをもとに作られた要約はそのまま残り、まだこれについて書かれている場合があります。

journal.window.agents.visible.text.a.code.is.already.open.but = コードはすでに有効ですが、コードは1度しか表示されません。新しく作成してから、エージェントからもう一度接続してください。

journal.window.agents.visible.text.a.domain.or.subdomain.whose.dns = AレコードとCAAレコードを追加できるDNSを持つドメインまたはサブドメイン

journal.window.agents.visible.text.a.key.you.created.doesn.t = 自分で作成したキーはこれらのアドレスでは動作しないため、同じネットワークのエージェントには渡さないでください。

journal.window.agents.visible.text.a.linux.server.on.the.internet = インターネット上のLinuxサーバー（パブリックIPv4アドレス、管理者権限のあるSSHログイン、ポート443の開放が必要）。どのプロバイダーでも構いません。

journal.window.agents.visible.text.a.record.points.at.your.server = Aレコードがサーバーを指している

journal.window.agents.visible.text.a.tunnel.that.ends.https.can = HTTPSを終端するトンネルは、エージェントの通信を読み取り、認証情報を再利用してジャーナルに接続できます。

journal.window.agents.visible.text.access = アクセス

journal.window.agents.visible.text.add = 追加

journal.window.agents.visible.text.add.these.two.records.for = 次の2件のレコードを追加してください。追加先:

journal.window.agents.visible.text.address = アドレス

journal.window.agents.visible.text.agents.connected.through.solstone.me.can = solstone.me経由で接続しているエージェントは、オフの間はジャーナルに接続できません。アドレスとエージェントは残ります。再びオンにすると同じアドレスを使い、持っている証明書が有効な間は新しい証明書は発行されません。

journal.window.agents.visible.text.agents.connected.through.solstone.me.stop = solstone.me経由で接続しているエージェントは、次のリクエストからジャーナルに接続できなくなります。

journal.window.agents.visible.text.agents.on.other.devices.on.your = Wi-FiやVPN上のほかのデバイスのエージェントは、これらのアドレスを使えます。そのデバイスと同じネットワークのアドレスを使ってください。ペアリングコードで接続して見せる範囲を選ぶまで、エージェントは何も読みません。

journal.window.agents.visible.text.agents.on.the.same.device.as = ジャーナルと同じデバイス上のエージェント

journal.window.agents.visible.text.agents.on.this.device.can.t = ジャーナルが動いているコンピューター上のエージェントはジャーナルに接続できません。接続済みのエージェントと見せる範囲は、再びオンにするときまで残ります。

journal.window.agents.visible.text.agents.on.this.device.stop.reaching = ジャーナルが動いているコンピューター上のエージェントは、数秒以内にジャーナルに接続できなくなります。

journal.window.agents.visible.text.agents.on.your.network = 同じネットワークのエージェント

journal.window.agents.visible.text.agents.you.connected.on.your.network = 同じネットワークで接続したエージェントは、数秒以内にジャーナルに接続できなくなります。

journal.window.agents.visible.text.an.agent.anywhere.test.this.route = どこからでも使えるエージェント · エージェントのネットワークからこの経路をテスト

journal.window.agents.visible.text.an.agent.anywhere.through.solstone.me = どこからでも使えるエージェント（solstone.me経由）

journal.window.agents.visible.text.an.agent.on.another.device.on = Wi-FiやVPN上のほかのデバイスのエージェント · そのデバイスと同じネットワークのアドレスを使用

journal.window.agents.visible.text.an.agent.that.uses.it.reaches = そのアドレスを使うエージェントはジャーナルではなく、そこにあるものへ接続します。ジャーナルが動いているコンピューター上の別のアカウントのジャーナルか、ジャーナルを装ったプログラムの可能性があります。

journal.window.agents.visible.text.and = および

journal.window.agents.visible.text.any.device.on.a.network.this = ジャーナルが動いているコンピューターと同じネットワーク上のどのデバイスからも接続できます。カフェやホテルのWi-Fiにいるほかの人や、VPNサービスのほかの利用者も含みますが、インターネット全体からは接続できません。

journal.window.agents.visible.text.both.records.found = 両方のレコードが見つかりました

journal.window.agents.visible.text.can.suggest.corrections = 修正を提案できる

journal.window.agents.visible.text.certificates.are.rationed.each.week.and = 証明書には週ごとの発行上限があり、今週分は上限に達しました。ジャーナルが自動で再試行します。

journal.window.agents.visible.text.check.the.address.starts.with = アドレスの先頭が次の文字列か確認してください:

journal.window.agents.visible.text.connect.one.to.let.it.search = エージェントを接続すると、選んだ範囲内でジャーナルを検索して読めるようになります。

journal.window.agents.visible.text.copied = コピーしました

journal.window.agents.visible.text.didn.t.expect.that.page.close = 見覚えのないページですか？ 閉じてください。コードを入力するまで何も接続されません。

journal.window.agents.visible.text.download.your.journal.s.public.lan = ここからジャーナルの公開LAN CA証明書をダウンロードし、エージェントが動いているコンピューターへ移動してください。そこで信頼する前に、SHA-256フィンガープリントを次の値と照合してください:

journal.window.agents.visible.text.eight.random.characters.with.nothing.of = 個人の情報を含まないランダムな8文字です。アドレスは正規の証明書を取得するため、公開の証明書ログに書き込まれます。その記録はずっと残ります。solstone.meをオフにしても残り、誰のものかではなく、アドレスが存在したことだけを示します。

journal.window.agents.visible.text.every.connected.agent.can.save.and = ここでの選択にかかわらず、すべてのエージェントは自分のメモを保存してもう一度見つけられます。

journal.window.agents.visible.text.facets = 分野

journal.window.agents.visible.text.finish.turning.it.on.in.the = サービスポータルでオンにする手続きを完了すると、ジャーナルが自動で引き継ぎます。

journal.window.agents.visible.text.from.the.device.running.your.journal = ジャーナルが動いているデバイスから

journal.window.agents.visible.text.how.your.agents.reach.your.journal = エージェントがジャーナルに接続する方法

journal.window.agents.visible.text.if.another.device.can.t.reach = ほかのデバイスから接続できない場合は、ジャーナルが動いているコンピューターのファイアウォールが着信接続をブロックしていないか確認してください。

journal.window.agents.visible.text.if.the.device.running.your.journal = ジャーナルが動いているデバイスでOpenSSHを一緒に動かせる場合は、暗号化されたバイト列をそのまま保って、管理している公開サーバーからTCPポート443をこのアドレスへ転送してください。

journal.window.agents.visible.text.if.you.haven.t.allowed.solstone = このジャーナルでsolstone.meをまだ許可していない場合は、一度オフにしてからもう一度オンにしてください。ジャーナルは約5分おきに自動で再試行を続けます。

journal.window.agents.visible.text.if.your.dns.host.s.form = DNSプロバイダーのフォームに入力欄が分かれている場合は、flagsを0、tagをissueにし、引用符の間のテキストを値に入れてください。この名前でプロキシやCDNを提供している場合はオフにしてください。CAAレコードによって、この正確な名前の証明書を取得できるのはこのジャーナルだけになりますが、ドメインのDNSを変更できる人はこの名前をカバーする証明書を取得できます。

journal.window.agents.visible.text.in.your.agent.add.your.journal = エージェントにジャーナルのアドレスを追加して、接続を始めてください。

journal.window.agents.visible.text.it.can.t.read.your.journal = もうジャーナルを読めません。アクティビティはジャーナルに残ります。

journal.window.agents.visible.text.it.hasn.t.tried.to.reach = それ以降、ジャーナルへの接続は試みていません。

journal.window.agents.visible.text.it.may.see = 見せる範囲

journal.window.agents.visible.text.it.prints.ready.when.it.s = 完了すると「ready」と表示されます。

journal.window.agents.visible.text.it.stays.connected.with.its.memories = 記憶と見せる範囲を保ったまま接続された状態ですが、再開するまでジャーナルを読むことも記憶を使うこともできません。

journal.window.agents.visible.text.it.works.once.and.expires.after = 1回限り有効で、10分後に期限が切れます。

journal.window.agents.visible.text.loading.agents = エージェントを読み込んでいます…

journal.window.agents.visible.text.local.address = ローカルアドレス

journal.window.agents.visible.text.local.socket = ローカルソケット

journal.window.agents.visible.text.make.a.pairing.code.first.your = 先にペアリングコードを作成してください。ジャーナルはコードが有効な間だけエージェントの接続開始を許可します。

journal.window.agents.visible.text.none.of.the.ways.an.agent = エージェントがジャーナルに接続する方法は、今どれも準備ができていません。

journal.window.agents.visible.text.on.a.public.server.you.control = 管理している公開サーバーで、暗号化されたバイト列をそのまま保って、OpenSSH経由でTCPポート443をジャーナルが動いているデバイスのこのソケットへ転送してください。SSHプロセスはジャーナルと同じアカウントで動かす必要があります。

journal.window.agents.visible.text.on.your.server.paste.this.as = セットアップを元に戻すには、サーバーで管理者としてこれを貼り付けてください:

journal.window.agents.visible.text.on.your.server.paste.this.as.variant2 = サーバーで管理者としてこれを貼り付けてください。ジャーナルの接続を通過させるだけのアカウントを追加し、サーバー上のプログラムが管理者権限なしでポート443以降を使えるようにします。

journal.window.agents.visible.text.only.an.agent.on.the.device = このアドレスを使えるのは、ジャーナルが動いているデバイス上のエージェントだけです。ペアリングコードで接続して見せる範囲を選ぶまで、エージェントは何も読みません。

journal.window.agents.visible.text.only.on.the.device.running.your = ジャーナルが動いているデバイス上のみ

journal.window.agents.visible.text.paused = 一時停止中

journal.window.agents.visible.text.pick.where.the.agent.is.first = 先にエージェントの場所を選んでください。ペアリングコードは選んだ場所でのみ有効です。

journal.window.agents.visible.text.ready = 準備完了

journal.window.agents.visible.text.socket = ソケット

journal.window.agents.visible.text.something.else.is.using.this.address = ほかのプログラムがこのアドレスを使っています。

journal.window.agents.visible.text.that.memory.isn.t.in.your = その記憶はもうジャーナルにありません。

journal.window.agents.visible.text.the.address.and.your.agents.are = アドレスとエージェントは残ります。再びオンにすると同じアドレスを使い、持っている証明書が有効な間は新しい証明書は発行されません。いずれの場合も、公開の証明書ログの記録は残ります。

journal.window.agents.visible.text.the.address.is.eight.random.characters = アドレスは個人の情報を含まないランダムな8文字です。正規の証明書を取得するため、公開の証明書ログに書き込まれます。その記録はずっと残り、誰のものかではなく、アドレスが存在したことだけを示します。

journal.window.agents.visible.text.the.address.s.certificate.is.past = このアドレスの証明書は更新期間を過ぎていますが、更新はまだ完了していません。ジャーナルは自動で再試行を続けます。先に証明書の期限が切れると、エージェント側に警告が表示されます。

journal.window.agents.visible.text.the.browser.on.that.device.opens = そのデバイスのブラウザでジャーナルのページが開きます。そこでジャーナルのLAN CAを信頼していない限り、証明書に関する警告が出る場合があります。

journal.window.agents.visible.text.the.device.running.your.journal.on = エージェントが接続するときにジャーナルが実行中でオンラインであること

journal.window.agents.visible.text.the.last.code.was.entered.wrong = 前のコードは入力ミスが多すぎたため、もう使えません。

journal.window.agents.visible.text.the.ones.you.connected.are.kept = 接続したエージェントと見せる範囲は、再びオンにするときまで残ります。アクティビティもジャーナルに残ります。

journal.window.agents.visible.text.the.open.code.no.longer.works = 有効なコードはもう使えません。このエージェント用に新しく作成してください。

journal.window.agents.visible.text.the.part.of.your.journal.that = ジャーナルのうちエージェントに対応する部分が動いていないため、これらのアドレスは閉じています。

journal.window.agents.visible.text.the.part.of.your.journal.that.variant2 = ジャーナルのうちエージェントに対応する部分が動いていないため、ジャーナルが動いているコンピューター上のエージェントは接続できません。

journal.window.agents.visible.text.the.relay.sol.pbc.runs.sees = { $slot1 }が運営するリレーには、両端のネットワークアドレス、接続日時、通過するデータ量が見えます。アドレスに公開されたルールにより、証明書を取得できるのはこのジャーナルだけで、リレーはできません。solstone.meの名前を管理している側（現在は{ $slot2 }とCloudflare）はそのルールを変更し、独自の証明書を取得して、エージェントが読む内容を読み取れます。{ $slot3 }はそうしません。新しい証明書は通常、公開の証明書ログに表示されます。そのようにして見られた認証情報を使うと、エージェントの接続を解除するまで、または自分で作成したキーの場合は取り消すまで、ジャーナルに接続できてしまいます。

journal.window.agents.visible.text.the.server.s.openssh.must.let = サーバーのOpenSSHで、この転送がポート443で外部からの接続を待ち受けられるようにする必要があります。GatewayPortsをyesに設定し、そのポートで待ち受けられるアカウントを使ってください。

journal.window.agents.visible.text.these.addresses.can.change.when.this = ジャーナルが動いているコンピューターがネットワークに接続し直すと、これらのアドレスが変わる場合があります。変わった場合は、エージェントに新しいアドレスを設定してください。新しいペアリングコードでもう一度接続が必要になることがあります。

journal.window.agents.visible.text.this.address.goes.into.public.certificate = このアドレスはこの先ずっと公開の証明書ログに残ります。

journal.window.agents.visible.text.this.code.is.no.longer.open = このコードはもう有効ではありません。すでにコードを入力した場合は、ブラウザでジャーナルのページを開いて完了してください。

journal.window.agents.visible.text.this.device.has.no.local.network = ジャーナルが動いているコンピューターには、今ジャーナルが使えるローカルネットワークやVPNのアドレスがありません。ジャーナルが使うのはローカルネットワークとVPNのアドレスのみで、パブリックアドレスや2台のデバイスを直接つないだケーブルは使いません。使えるネットワークに接続すると、自動でアドレスを開きます。

journal.window.agents.visible.text.this.device.isn.t.reaching.solstone = ジャーナルが動いているコンピューターが今solstone.meに接続できていないため、エージェントはsolstone.me経由でジャーナルに接続できません。ジャーナルは自動で再試行を続けます。

journal.window.agents.visible.text.this.isn.t.available.in.this = このバージョンのジャーナルではまだ利用できません。

journal.window.agents.visible.text.this.isn.t.available.on.windows = windowsではまだ利用できません。

journal.window.agents.visible.text.turn.it.on = オンにする

journal.window.agents.visible.text.turn.this.on.for.agents.on = Tailscaleなど、Wi-FiやVPN上のほかのデバイスのエージェントを使うにはオンにしてください。オンの間は、カフェやホテルのWi-Fiを含め、ジャーナルが動いているコンピューターと同じネットワーク上のどのデバイスからもアドレスに接続できます。ペアリングコードで接続して見せる範囲を選ぶまで、エージェントは何も読みません。

journal.window.agents.visible.text.two.records.at.your.dns.host = DNSプロバイダーに設定する2件のレコード

journal.window.agents.visible.text.until.it.can.these.addresses.stay = 読み取れるようになるまで、これらのアドレスは閉じたままです。接続済みのエージェントと見せる範囲は変わりません。

journal.window.agents.visible.text.until.it.can.this.stays.as = 読み取れるようになるまで、この設定はそのままになり、今はジャーナルが動いているコンピューター上のエージェントもジャーナルに接続できません。接続済みのエージェントと見せる範囲は変わりません。

journal.window.agents.visible.text.until.this.clears.don.t.enter = これが解消するまで、このアドレスから開いたページでペアリングコードを入力しないでください。開いている場合は閉じてください。

journal.window.agents.visible.text.waiting.for.you.to.approve.solstone = サービスポータルでsolstone.meを承認するのを待っています。リクエストは約15分間有効です。

journal.window.agents.visible.text.waiting.for.your.agent.this.updates = エージェントを待っています。接続されると更新されます。

journal.window.agents.visible.text.what.you.need = 必要なもの

journal.window.agents.visible.text.what.your.agents.asked.and.what = エージェントが質問した内容と返ってきた内容。ジャーナルに残っています。

journal.window.agents.visible.text.when.it.s.on.agents.use = オンのとき、エージェントは次のいずれかのアドレスを使います:

journal.window.agents.visible.text.where.is.this.agent = このエージェントはどこにありますか？

journal.window.agents.visible.text.whichever.way.an.agent.uses.it = エージェントが読むのは許可した範囲のみです。

journal.window.agents.visible.text.you.approve.it.in.the.services = サービスポータルで承認すると、ここでオンになります。

journal.window.agents.visible.text.you.can.leave.this.page.while = ジャーナルを実行したまま、このページを離れても構いません。ネットワークが変わったあと、ジャーナルがサーバーに再接続します。

journal.window.agents.visible.text.your.browser.opens.your.journal.s = ブラウザでジャーナルのページが開きます。

journal.window.agents.visible.text.your.browser.shows.it.in.the = ブラウザの証明書の詳細に表示されます。

journal.window.agents.visible.text.your.journal.can.t.read.or = これらのアドレス用の証明書を読み取ることも作成することもできないため、アドレスを開いていません。ジャーナルは自動で再試行を続けます。

journal.window.agents.visible.text.your.journal.can.t.read.this = 今はジャーナルが動いているコンピューターのネットワークアドレスを読み取れないため、アドレスを開いていません。ジャーナルは自動で再試行を続けます。

journal.window.agents.visible.text.your.journal.couldn.t.open.its = 同じネットワーク上のアドレスを開けませんでした。ジャーナルは自動で再試行を続けます。

journal.window.agents.visible.text.your.journal.couldn.t.read.its = ジャーナルは記憶を読み取れませんでした。

journal.window.agents.visible.text.your.journal.couldn.t.read.these = ジャーナルはこれらの記憶を読み取れませんでした。

journal.window.agents.visible.text.your.journal.does.this.itself.you = ジャーナルが自分で処理します。このページを離れても構いません。

journal.window.agents.visible.text.your.journal.is.asking.solstone.me = ジャーナルは今solstone.meにアドレスをリクエストしています。

journal.window.agents.visible.text.your.journal.is.reopening.its.addresses = ジャーナルは同じネットワーク上のアドレスを開き直しています。

journal.window.agents.visible.text.your.journal.lost.its.certificate.registration = ジャーナルは証明書の登録を失いました。登録を置き換えてから、CAAレコードを下の新しい行の内容に更新してください。

journal.window.agents.visible.text.your.journal.records.each.request.you = ジャーナルは各リクエストを残します。見せる範囲の変更や接続解除はいつでもできます。

journal.window.agents.visible.text.your.journal.s.address = ジャーナルのアドレス

journal.window.agents.visible.text.your.journal.s.certificate.for.these = これらのアドレスに対するジャーナルの証明書のSHA-256フィンガープリントは次のとおりです:

journal.window.agents.visible.text.your.journal.s.settings.file.has = ジャーナルの設定ファイルにこの項目の解釈できない値があるため、オフのままになっています。オンにするとその値が置き換わります。

journal.window.agents.visible.text.your.journal.s.settings.file.has.variant2 = ジャーナルの設定ファイルにこの項目の解釈できない値があるため、ジャーナルが動いているコンピューター上のエージェントは入れなくなっています。オンにするとその値が置き換わります。

journal.window.agents.visible.text.your.server = サーバー

journal.window.agents.visible.text.your.solstone.me.address.stays.yours = どちらの場合も、solstone.meのアドレスは自分のもののままです。ここでオフにしても、サービスポータルの設定は変わりません。サービスポータルで管理でき、戻れば同じアドレスになります。

journal.window.agents.visible.text.your.whole.journal.includes.everything.now = ジャーナル全体には、今あるものとあとから追加されるものすべて（あとから作る分野も含みます）が含まれます。選んだ分野は中身が増えると自動的に広がりますが、あとから作る分野は含まれません。

journal.window.agents.window.explanation.a.key.you.created.anyone.holding = 自分で作成したキーです。一時停止または取り消すまで、そのキーを持つ人は誰でも、見せる範囲を読めます。

journal.window.agents.window.explanation.a.newer.code.was.made.so = 新しいコードが作成されたため、このコードはもう使えません。ここで新しいコードを作成し、エージェントからもう一度接続してください。

journal.window.agents.window.explanation.add.the.address.where.your.agent = エージェントがMCPサーバーを求める場所にアドレスを追加し、接続を依頼してください。すでにアドレスがある場合は、もう一度接続を依頼してください。

journal.window.agents.window.explanation.agents.anywhere.like.claude.on.the = ChatGPTやClaudeなどのエージェントが、どこからでも、{ $slot1 }が運営するリレー経由でジャーナル専用のアドレスに接続できます。

journal.window.agents.window.explanation.agents.anywhere.reach.your.journal.at = エージェントが、所有しているドメイン上のアドレスを使って、どこからでもジャーナルに接続できます。

journal.window.agents.window.explanation.agents.can.reach.your.journal.through = エージェントはsolstone.me経由でジャーナルに接続できます。

journal.window.agents.window.explanation.agents.on.this.device.and.anywhere = ジャーナルが動いているコンピューター上のエージェントと、どこからでもsolstone.me経由で接続するエージェントが、ジャーナルに接続できます。

journal.window.agents.window.explanation.agents.on.this.device.can.reach = ジャーナルが動いているコンピューター上のエージェントがジャーナルに接続できます。

journal.window.agents.window.explanation.agents.on.this.device.can.reach.variant2 = ジャーナルが動いているコンピューター上のエージェントがジャーナルに接続できます。solstone.meは動作していません。

journal.window.agents.window.explanation.agents.on.this.device.can.reach.variant3 = ジャーナルが動いているコンピューター上のエージェントがジャーナルに接続できます。solstone.meは今ジャーナルに接続できていません。

journal.window.agents.window.explanation.agents.on.this.device.can.t = ジャーナルが動いているコンピューター上のエージェントは、今ジャーナルに接続できません。

journal.window.agents.window.explanation.agents.on.your.network.can.reach = 同じネットワークのエージェントがジャーナルに接続できます。

journal.window.agents.window.explanation.anywhere.at.your.own.domain = どこからでも（自分のドメイン）

journal.window.agents.window.explanation.by.default.agents.on.this.device = デフォルトでは、ジャーナルが動いているコンピューター上のエージェントがジャーナルに直接接続します。Wi-FiやVPN上のエージェントも、オンにすれば接続できます。

journal.window.agents.window.explanation.checking.your.address.from.the.outside = 外からアドレスを確認しています

journal.window.agents.window.explanation.choose.what.the.agent.may.see = エージェントに見せる範囲を選び、そのページでコードを入力して接続してください。

journal.window.agents.window.explanation.clear.the.socket.problem = ソケットの問題を解消

journal.window.agents.window.explanation.connect.an.agent.again = エージェントをもう一度接続

journal.window.agents.window.explanation.connected.to.your.server = サーバーに接続済み

journal.window.agents.window.explanation.connecting.to.the.relay = リレーに接続しています

journal.window.agents.window.explanation.delete.the.a.record.at.your = DNSプロバイダーでまずAレコードを削除し、次にCAAレコードを削除するか、両方を一緒に削除してください。使わなくなったサーバーを指すAレコードを残さないでください。

journal.window.agents.window.explanation.getting.a.certificate.for.it.its = アドレスの証明書を取得中（1分未満）

journal.window.agents.window.explanation.getting.the.certificate.its.key.never = 証明書を取得中

journal.window.agents.window.explanation.getting.your.journal.its.address = ジャーナルのアドレスを取得中

journal.window.agents.window.explanation.in.claude.add.the.address.as = Claudeで、アドレスをカスタムコネクターとして追加してから接続してください。

journal.window.agents.window.explanation.in.claude.if.solstone.is.in = Claudeのコネクターディレクトリでsolstoneを選んで接続してください。見つからない場合は、アドレスをカスタムコネクターとして追加してから接続してください。

journal.window.agents.window.explanation.neither.way.is.on.right.now = 今、どちらの方法もオンになっていません。

journal.window.agents.window.explanation.none.of.its.memories.are.left = このエージェントの記憶はジャーナルに1件も残っていません。

journal.window.agents.window.explanation.nothing.until.you.choose = 選ぶまで何も見せません

journal.window.agents.window.explanation.on.another.device.on.your.wifi = Wi-FiやVPN上のほかのデバイスで

journal.window.agents.window.explanation.on.bringing.your.address.back = オン（アドレスを戻しています）

journal.window.agents.window.explanation.on.the.device.running.your.journal = ジャーナルが動いているデバイスで

journal.window.agents.window.explanation.on.waiting.for.you = オン（承認待ち）

journal.window.agents.window.explanation.operated.by.sol.pbc = { $slot1 }が運営

journal.window.agents.window.explanation.paired.in.your.browser.it.can = ブラウザでペアリングしました。一時停止または接続を解除するまで、見せる範囲を読めます。30日間ジャーナルを使わないと、再開するまで一時停止になります。

journal.window.agents.window.explanation.paused.after.days.unused = 30日間未使用のため一時停止中

journal.window.agents.window.explanation.sol.pbc.is.never.in.the = { $slot1 }が経路に入ることは決してありません

journal.window.agents.window.explanation.something.else.is.using.it = ほかのプログラムが使っています

journal.window.agents.window.explanation.something.else.on.this.device.is = ジャーナルが動いているコンピューター上のほかのプログラムが、エージェント向けのジャーナルのアドレスを使っています。

journal.window.agents.window.explanation.something.else.on.this.device.is.variant2 = ジャーナルが動いているコンピューター上のほかのプログラムが、同じネットワークのエージェント向けのアドレスの1つを使っています。

journal.window.agents.window.explanation.the.device.running.your.journal = ジャーナルが動いているデバイス

journal.window.agents.window.explanation.the.local.address.is.in.use = ローカルアドレスは使用中または予約済みです。再試行する前に解放してください。

journal.window.agents.window.explanation.this.code.expired.before.an.agent = エージェントが使う前にこのコードの期限が切れました。新しく作成してから、エージェントからもう一度接続してください。

journal.window.agents.window.explanation.this.code.was.entered.wrong.too = このコードは入力ミスが多すぎたため、もう使えません。新しく作成してから、エージェントからもう一度接続してください。

journal.window.agents.window.explanation.this.isn.t.available.in.this = このバージョンのジャーナルではまだ利用できません。

journal.window.agents.window.explanation.this.isn.t.available.on.windows = windowsではまだ利用できません。

journal.window.agents.window.explanation.this.memory.couldn.t.be.read = この記憶を読み取れませんでした。

journal.window.agents.window.explanation.turn.off.agents.on.this.device = ジャーナルが動いているコンピューター上のエージェントをオフにする

journal.window.agents.window.explanation.use.this.address.only.for.an = このアドレスは、ジャーナルが動いているデバイス上のエージェントにのみ使ってください。ほかのデバイスのエージェントには、同じネットワークのエージェントをオンにしてネットワークアドレスを使ってください。

journal.window.agents.window.explanation.your.journal.couldn.t.read.all = ジャーナルは一部を読み取れませんでした。残りは下にあります。

journal.window.agents.window.explanation.your.journal.couldn.t.read.these = ジャーナルはこれらの記憶を読み取れませんでした。

journal.window.agents.window.explanation.your.journal.holds.its.own.private = ジャーナルは自分の秘密鍵を保管しています。リレーは読めない暗号化バイト列をそのまま通します。{ $slot1 }には暗号化された接続があったことが見えます。

journal.window.agents.window.explanation.your.journal.s.addresses.on.your = 同じネットワーク上のジャーナルのアドレスは、今開いていません。

journal.window.agents.window.explanation.your.server.s.public.ipv4.address = サーバーのパブリックIPv4アドレス

journal.window.agents.window.state.text.already.stored = 保存済み

journal.window.agents.window.state.text.an.earlier.agent = 以前のエージェント

journal.window.agents.window.state.text.another.address = 別のアドレス

journal.window.agents.window.state.text.another.agent = 別のエージェント

journal.window.agents.window.state.text.anywhere.through.solstone.me = solstone.me経由でどこからでも

journal.window.agents.window.state.text.both.records.found = 両方のレコードが見つかりました

journal.window.agents.window.state.text.change.address = アドレスを変更

journal.window.agents.window.state.text.closed.here = ここでは閉じています

journal.window.agents.window.state.text.couldn.t.complete = 完了できませんでした

journal.window.agents.window.state.text.disconnect.agent = エージェントの接続を解除

journal.window.agents.window.state.text.listening.here = ここで待ち受け中

journal.window.agents.window.state.text.no.address.yet = まだアドレスはありません

journal.window.agents.window.state.text.not.checked.yet = まだ確認していません

journal.window.agents.window.state.text.not.ready.yet = まだ準備ができていません

journal.window.agents.window.state.text.nothing.matched = 一致するものはありませんでした

journal.window.agents.window.state.text.original.deleted = 元のファイルを削除済み

journal.window.agents.window.state.text.paused.by.you = 自分で一時停止中

journal.window.agents.window.state.text.remove.address = アドレスを外す

journal.window.agents.window.state.text.replace.registration = 登録を置き換える

journal.window.agents.window.state.text.revoke.key = キーを取り消す

journal.window.agents.window.state.text.save.name = 名前を保存

journal.window.agents.window.state.text.unknown.ending = 結果不明

journal.window.agents.window.state.text.your.server = サーバー

journal.window.backup.age.backup.failed.clock = バックアップを作成できませんでした · { $recorded_at }

journal.window.backup.age.backup.failed.day = { $quantity ->
   *[other] { $count }日前にバックアップを作成できませんでした
}

journal.window.backup.age.backup.failed.hour = { $quantity ->
   *[other] { $count }時間前にバックアップを作成できませんでした
}

journal.window.backup.age.backup.failed.minute = { $quantity ->
   *[other] { $count }分前にバックアップを作成できませんでした
}

journal.window.backup.age.backup.failed.month = { $quantity ->
   *[other] { $count }か月前にバックアップを作成できませんでした
}

journal.window.backup.age.backup.failed.second = { $quantity ->
   *[other] { $count }秒前にバックアップを作成できませんでした
}

journal.window.backup.age.backup.failed.week = { $quantity ->
   *[other] { $count }週間前にバックアップを作成できませんでした
}

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
   *[other] { $count }日前
}

journal.window.backup.age.elapsed.hour = { $quantity ->
   *[other] { $count }時間前
}

journal.window.backup.age.elapsed.minute = { $quantity ->
   *[other] { $count }分前
}

journal.window.backup.age.elapsed.month = { $quantity ->
   *[other] { $count }か月前
}

journal.window.backup.age.elapsed.second = { $quantity ->
   *[other] { $count }秒前
}

journal.window.backup.age.elapsed.week = { $quantity ->
   *[other] { $count }週間前
}

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days = { $days_quantity ->
   *[other] ジャーナルの{ $days }日分（{ $backup_size }）がそのバックアップにしかありません。
}

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
   *[other] 古い元のファイルの{ $days }日分（{ $backup_size }）はこのバックアップにしかコピーがないため、ジャーナルはまだ削除しません。先に復元してから、戻ってバックアップをオフにして削除してください。
}

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
   *[other] 古い元のファイルの{ $days }日分（{ $backup_size }）はこのバックアップにしかコピーがないため、ジャーナルはまだ削除しません。先に復元してから、戻ってバックアップをオフにして削除してください。ここでこのバックアップを削除しても、サービスポータルの設定は変わりません。
}

journal.window.backup.copy.action.labels.confirm.key = キーを確認

journal.window.backup.copy.action.labels.backup.now = 今すぐバックアップ

journal.window.backup.copy.action.labels.cancel = キャンセル

journal.window.backup.copy.action.labels.change.destination = 保存先を変更

journal.window.backup.copy.action.labels.check.cleanup = もう一度確認

journal.window.backup.copy.action.labels.cleanup.blocked = ジャーナルのタスクが停止したか確認できませんでした。バックアップ操作を続けるには、このタスクを停止する必要があります。

journal.window.backup.copy.action.labels.cleanup.checking = バックアップの利用可否を確認しています

journal.window.backup.copy.action.labels.cleanup.contended = しばらくしてからもう一度確認してください。

journal.window.backup.copy.action.labels.cleanup.waiting = バックアップ操作は待機中です

journal.window.backup.copy.action.labels.confirm.rotated.key = 新しいキーを確認

journal.window.backup.copy.action.labels.enable = バックアップをオンにする

journal.window.backup.copy.action.labels.finish.cleanup = バックアップの停止を完了

journal.window.backup.copy.action.labels.finish.task = タスクの停止を完了

journal.window.backup.copy.action.labels.finishing.cleanup = バックアップを停止しています…

journal.window.backup.copy.action.labels.finishing.task = タスクを停止しています…

journal.window.backup.copy.action.labels.pause = バックアップを一時停止

journal.window.backup.copy.action.labels.resume = バックアップを再開

journal.window.backup.copy.action.labels.rotate.key = 復旧キーを置き換える

journal.window.backup.copy.action.labels.save.destination = 保存先を保存

journal.window.backup.copy.action.labels.save.retention = これらの数値を保存

journal.window.backup.copy.action.labels.start = 始める

journal.window.backup.copy.action.labels.teardown = バックアップをオフにして削除

journal.window.backup.copy.action.labels.try.again = 再試行

journal.window.backup.copy.action.labels.understand = 理解しました

journal.window.backup.copy.action.labels.view.key = 復旧キーを表示

journal.window.backup.copy.brand.lock = ジャーナルはいつも非公開で、自分だけのものです。

journal.window.backup.copy.confirm.escape = キーをもう一度見る

journal.window.backup.copy.confirm.prompt = 今控えた復旧キーを入力してください。

journal.window.backup.copy.destination.edit.checking = 保存先を確認しています…

journal.window.backup.copy.destination.edit.confirm.action = 新しい保存先を使う

journal.window.backup.copy.destination.edit.confirm.days.unavailable = そのバックアップにしかないジャーナルの日数を、今は確認できません。

journal.window.backup.copy.destination.edit.confirm.lead = 既存のバックアップは手付かずのまま残ります。切り替えると、ジャーナルはそこへのバックアップもそこからの復元も行わなくなります。

journal.window.backup.copy.destination.edit.confirm.title = 新しい場所にバックアップしますか？

journal.window.backup.copy.destination.edit.keep.hint = 今の認証情報を残すには、両方空のままにしてください。

journal.window.backup.copy.destination.edit.lead = リポジトリ、認証情報、またはその両方を変更できます。復旧キーは変わりません。

journal.window.backup.copy.destination.edit.no.change = それはすでに保存先として設定されています。

journal.window.backup.copy.destination.edit.partial.credentials = 両方を入力するか、今の認証情報を残す場合は両方空のままにしてください。

journal.window.backup.copy.destination.edit.refusals.access = ストレージがアクセスを拒否したため、何も保存されていません。バケット名と、この認証情報で読み取り、書き込み、削除ができることを確認してください。

journal.window.backup.copy.destination.edit.refusals.auth.failed = 保存先が認証情報を拒否したため、何も保存されていません。確認してからもう一度お試しください。

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = ストレージはこの認証情報を受け入れましたが、ジャーナル自身のキーではそこのバックアップを開けなかったため、何も保存されませんでした。この問題についてヘルプを見てください。

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = この認証情報ではその名前のバケットを開けないため、何も保存されていません。リポジトリのバケット名を確認してください。

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = それはすでに保存先として設定されています。

journal.window.backup.copy.destination.edit.refusals.locked = そこのバックアップが処理中のため、何も保存されていません。しばらくしてからもう一度お試しください。

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = そこに復旧キーで開けないバックアップがすでにあり、何も保存されていません。別の保存先を選んでください。

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = そこで前のセットアップが中断されて完了できないため、何も保存されていません。バケット内の空のフォルダを使ってください。

journal.window.backup.copy.destination.edit.refusals.timeout = 保存先が時間内に応答しなかったため、何も保存されていません。リポジトリと認証情報を確認してからもう一度お試しください。

journal.window.backup.copy.destination.edit.refusals.unreachable = 保存先に接続できなかったため、何も保存されていません。リポジトリと認証情報を確認してからもう一度お試しください。

journal.window.backup.copy.destination.edit.saved.credentials = 保存しました。新しい認証情報でバックアップを開けます。

journal.window.backup.copy.destination.edit.saved.existing = 保存しました。そこにはジャーナルで開けるバックアップ用ストレージがすでにあるため、それを使います。保存の際に、そこに完全なコピーがあるかどうかは確認しないので、ほかのコピーがある場合は残しておいてください。

journal.window.backup.copy.destination.edit.saved.new = 保存しました。そこにはまだバックアップがなかったため、ジャーナルが新しくセットアップしました。

journal.window.backup.copy.destination.existing.action = このバックアップを使う

journal.window.backup.copy.destination.existing.back = 別の保存先を入力

journal.window.backup.copy.destination.existing.lead = そこにすでにジャーナルのバックアップがあります。使うと、新しいコピーが中の既存コピーに追加されます。

journal.window.backup.copy.destination.existing.saved = 保存しました。そこにすでにジャーナルのバックアップがあるため、バックアップをオンにするときに確認を求めます。

journal.window.backup.copy.destination.existing.shared = 別のコンピューター上のジャーナルのコピーもそこへバックアップしている場合、両方のコンピューターが1つのバックアップを共有します。どちらかでバックアップをオフにして削除すると、両方で削除されます。

journal.window.backup.copy.destination.existing.title = すでにあるバックアップを使いますか？

journal.window.backup.copy.destination.field.labels.access.key.id = アクセスキーID

journal.window.backup.copy.destination.field.labels.b2.application.key = Application Key

journal.window.backup.copy.destination.field.labels.b2.key.id = キーID

journal.window.backup.copy.destination.field.labels.backend = 保存先の種類

journal.window.backup.copy.destination.field.labels.repository = リポジトリ

journal.window.backup.copy.destination.field.labels.secret.access.key = シークレットアクセスキー

journal.window.backup.copy.destination.in.use.saved = バックアップをオンにすると、保存した保存先を使います:

journal.window.backup.copy.destination.in.use.unsaved = バックアップをオンにする前にこの保存先を保存するか、これらの入力欄を空にして保存済みの保存先を使ってください:

journal.window.backup.copy.destination.in.use.unsaved.first = バックアップをオンにする前にこの保存先を保存してください。

journal.window.backup.copy.destination.modes.byo.desc = 自分のバケット、自分の認証情報。デフォルトです。

journal.window.backup.copy.destination.modes.byo.note = { $slot1 }が経路に入ることは決してありません。

journal.window.backup.copy.destination.modes.byo.title = 自分で用意

journal.window.backup.copy.destination.modes.hosted.cta = バックアップをセットアップ →

journal.window.backup.copy.destination.modes.hosted.desc = { $slot1 }がデバイス外の部分を運営します。

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 }が保管するのは、デバイスの外に出る前にデバイス上で暗号化されたコピーのみです。

journal.window.backup.copy.destination.modes.hosted.title = { $slot1 }が運営

journal.window.backup.copy.destination.object.lock.summary = バケットのセットアップのメモ

journal.window.backup.copy.destination.object.lock.warning = バケットでComplianceモードのObject Lockを有効にしないでください。古いバックアップの削除やロックの解除と競合します。変更不可の設定が必要な場合は、Governanceモードを使ってください。

journal.window.backup.copy.destination.reason.labels.access = ストレージがアクセスを拒否しました。バケット名と、この認証情報で読み取り、書き込み、削除ができることを確認してください。

journal.window.backup.copy.destination.reason.labels.auth.failed = 保存先がキーまたは認証情報を拒否しました。保存先の詳細を確認してからもう一度お試しください。

journal.window.backup.copy.destination.reason.labels.bucket.not.found = この認証情報ではその名前のバケットを開けません。リポジトリにストレージキーの名前ではなくバケットの名前が使われていることを確認してください。バケットがまだない場合は、先にストレージプロバイダー側で作成してください。

journal.window.backup.copy.destination.reason.labels.credentials.refused = 保存先が認証情報を拒否しました。確認してからもう一度お試しください。

journal.window.backup.copy.destination.reason.labels.locked = 保存先が処理中です。しばらくしてからもう一度お試しください。

journal.window.backup.copy.destination.reason.labels.repo.exists = 保存先に接続でき、すでにセットアップ済みです。

journal.window.backup.copy.destination.reason.labels.repo.missing = 保存先に接続でき、セットアップが必要です。

journal.window.backup.copy.destination.reason.labels.repository.key.refused = そこに復旧キーで開けないバックアップがすでにあります。別の保存先を選んでください。

journal.window.backup.copy.destination.reason.labels.setup.cut.short = そこで前のセットアップが中断され、完了できません。バケット内の空のフォルダを使ってください。

journal.window.backup.copy.destination.reason.labels.timeout = 保存先が時間内に応答しませんでした。しばらくしてからもう一度お試しください。

journal.window.backup.copy.destination.reason.labels.unreachable = 保存先に接続できませんでした。バックアップの保存先を確認してからもう一度お試しください。

journal.window.backup.copy.destination.repository.hint = バケット用のresticリポジトリ（例: { $slot1 }）

journal.window.backup.copy.educate.stakes = 復元には2つのものが必要です: 復旧キー、そしてストレージの詳細またはサービスポータルへのサインインです。復旧キーをなくすと、{ $slot1 }を含めて、誰もバックアップを復元できません。

journal.window.backup.copy.error.intro = 完了できませんでした。再試行し、また起きる場合はヘルプを見てください。

journal.window.backup.copy.hosted.location.detail.summary = 正確な保存場所

journal.window.backup.copy.hosted.location.label = { $slot1 }が運営するストレージ

journal.window.backup.copy.hosted.manage.label = サービスポータルでバックアップを管理 →

journal.window.backup.copy.hosted.open.portal = サービスポータルを開く

journal.window.backup.copy.hosted.setup.hint = { $slot1 }が運営する暗号化バックアップをセットアップします。開いたサービスポータルでオンにする手続きを完了し、ここに戻ってください。ジャーナルはデバイス上にとどまり、暗号化されたコピーのみが{ $slot2 }の運営するストレージへ送られます。{ $slot3 }がそれを読むことは決してできません。

journal.window.backup.copy.intro.bullets.item1 = デバイスの外に出る前にデバイス上で暗号化

journal.window.backup.copy.intro.bullets.item2 = 常に任意

journal.window.backup.copy.intro.bullets.item3 = いつでも削除できます

journal.window.backup.copy.intro.optional = ジャーナルはデバイス上にあります。バックアップは任意です。

journal.window.backup.copy.intro.steps = 復旧キーを保存してから、暗号化バックアップの保存先を選びます。復元にはその復旧キーと、もう1つが必要です: ストレージの詳細、または{ $slot1 }がストレージを運営している場合はサービスポータルへのサインインです。

journal.window.backup.copy.intro.subtitle = ジャーナルの暗号化されたコピーを安全な場所に作成します。読めるのは自分だけです。

journal.window.backup.copy.intro.title = 暗号化バックアップ

journal.window.backup.copy.key.clipboard.caveat = コピーすると復旧キーがクリップボードに入ります。保存したら消去してください。

journal.window.backup.copy.key.continue = 続ける

journal.window.backup.copy.key.copy.failed = 復旧キーをコピーできませんでした。続ける前にファイルに保存するか、書き留めてください。

journal.window.backup.copy.key.copy.label = コピー

journal.window.backup.copy.key.pm.caution = 復旧キーは信頼するパスワードマネージャーにのみ保存してください。{ $slot1 }が特定の製品を勧めることはありません。

journal.window.backup.copy.key.save.failed = 復旧キーを保存できませんでした。続ける前にコピーするか、書き留めてください。

journal.window.backup.copy.key.save.key = 復旧キーを保存

journal.window.backup.copy.key.theft.honesty = 復旧キーを持つ人は誰でも、バックアップの中身をすべて読めます。マスターパスワードと同じように保管してください。

journal.window.backup.copy.management.destructive.action = バックアップをオフにして削除

journal.window.backup.copy.management.destructive.caption = 暗号化バックアップを削除し、新しいバックアップを停止します。ジャーナルはそのまま残ります。

journal.window.backup.copy.management.pause.caption = 再開するまで、バックアップ、抜き取りチェック、整理、メディアのバックアップ移動を停止します。バックアップ、キー、履歴はそのまま残ります。

journal.window.backup.copy.management.pause.title = バックアップを一時停止

journal.window.backup.copy.management.paused.body = 再開するまでバックアップは実行されません。バックアップはそのまま残ります。

journal.window.backup.copy.management.paused.hosted.note = 一時停止しても、サービスポータルで暗号化バックアップはオフになりません。

journal.window.backup.copy.management.paused.title = バックアップは一時停止中

journal.window.backup.copy.management.retention.hint = ジャーナルは、各時間、日、週、月で最新のコピーをこれらの数まで残します。残りは整理で削除されることがあります。

journal.window.backup.copy.management.retention.labels.daily = 毎日

journal.window.backup.copy.management.retention.labels.hourly = 時間ごと

journal.window.backup.copy.management.retention.labels.monthly = 毎月

journal.window.backup.copy.management.retention.labels.weekly = 毎週

journal.window.backup.copy.management.rotate.confirm.action = キーを置き換える

journal.window.backup.copy.management.rotate.confirm.body = 離れる前に、次の画面で新しいキーを保存して確認してください。古いキーを置き換えると、次のバックアップが完了するまで、どちらのキーでも新しいコンピューターにジャーナルを復元できません。バックアップが一時停止中の場合は、再開してバックアップを作成してください。

journal.window.backup.copy.management.rotate.confirm.cancel = 今のキーを残す

journal.window.backup.copy.management.rotate.confirm.leak = すでにバックアップを開いたりコピーしたりした人は、コピーしたものを引き続き読めます。その人が保存先にもアクセスできる場合は、バックアップの残りの部分と、それより新しいバックアップもすべて読めます。すべてを削除できる可能性もあります。

journal.window.backup.copy.management.rotate.confirm.leak.hosted = このジャーナルの所有者としてサービスポータルにサインインできる人なら、誰でもバックアップの保存先にアクセスできます。ほかの人も所有者としてサインインできる可能性がある場合は、キーを置き換える前に、サービスポータルでその人を締め出してください。サインインコードはメールに届くので、メールを開けるのが自分だけであることを確認してください。次に、サービスポータルで自分のものではないメールアドレスまたはパスキーをすべて外し、ほかのすべてのデバイスからサインアウトしてください。外せないものがある場合は、それでもキーを置き換えて、ヘルプを見てください。この手順の前にすでに置き換えていた場合も、ここでキーを置き換えてください。すでにバックアップを開いた人は、あと最大3日間、保存先にアクセスできる可能性があり、次のバックアップの中に新しいキーを見つけることがあります。誰かがバックアップを開いた可能性がある場合は、3日後にもう一度キーを置き換えてください。

journal.window.backup.copy.management.rotate.confirm.leak.own = その人がストレージにアクセスできないようにするには、まずキーの置き換えを完了して、新しいキーを保存してください。次に、ストレージプロバイダー側で新しい認証情報を作り、「保存先を変更」でここに入力してから、プロバイダー側で古い認証情報をすぐに削除してください。

journal.window.backup.copy.management.rotate.confirm.leak.title = ほかの人が古いキーを持っている可能性がある場合は、キーを置き換えても十分ではないことがあります

journal.window.backup.copy.management.rotate.confirm.leak.wait = まずこれを完了してください。完了したら、ほかの人がストレージにアクセスできないようにする方法をここで読めます。

journal.window.backup.copy.management.rotate.confirm.title = 復旧キーを置き換えますか？

journal.window.backup.copy.management.rotate.failed.changing = 新しい復旧キーへの変更が完了しませんでした。「復旧キーを表示」を選んで新しいキーを保存し、古いキーも残してください。もう一度キーを置き換えて同じ新しいキーで完了してください。それでもうまくいかない場合は、ヘルプを見てください。

journal.window.backup.copy.management.rotate.failed.left = バックアップの構成が変わったか、確認できなかったため、復旧キーは置き換えられませんでした。もう一度「復旧キーを置き換える」を選び、まず表示される内容を読んでください。また起きる場合は、ヘルプを見てください。

journal.window.backup.copy.management.rotate.failed.replaced = 「復旧キーを表示」を選んで、表示されたキーを保存してください。今はこれが復旧キーです。このキーで作成したバックアップが完了すると、このキーで復元できるようになります。

journal.window.backup.copy.management.rotate.failed.unchanged = 復旧キーは置き換えられませんでした。保存済みのキーをそのまま保管してください。

journal.window.backup.copy.management.rotate.key.caption = キーを置き換えると、古いキーではバックアップを復元できなくなります。ここで新しいキーを作るのに古いキーは要りません。バックアップはそのまま残り、次のバックアップでは新しい分だけが追加されます。以前のストレージにバックアップを残してきた場合は、そのときのキーを残しておいてください。

journal.window.backup.copy.management.rotate.key.summary = 復旧キーを置き換える

journal.window.backup.copy.management.rotate.left.at = 以前のストレージ「{ $where }」で、キーの変更が完了しませんでした。

journal.window.backup.copy.management.rotate.left.body = ここでキーを置き換えられます。以前のバックアップがまだ残っている場合、置き換えるとジャーナルはそのバックアップを手放します。ジャーナルはそのバックアップを二度と使えず、新しいキーでは開けませんが、古いキーを持っている人は引き続き開ける可能性があります。まだ必要になるかもしれない場合は、先にヘルプを見てください。

journal.window.backup.copy.management.rotate.left.earlier = 以前のストレージで、キーの変更が完了しませんでした。

journal.window.backup.copy.management.rotate.left.hosted = sol pbcが運営する以前の暗号化バックアップで、キーの変更が完了しませんでした。

journal.window.backup.copy.management.rotate.left.refused = ジャーナルはこのストレージにバックアップできないため、今回は何も保存されませんでした。このストレージには以前の復旧キーが必要なバックアップがあるか、ストレージを確認できなかった可能性があります。もう一度試すか、別のバケットまたはフォルダを選んでください。それでもうまくいかない場合は、ヘルプを見てください。

journal.window.backup.copy.management.rotate.left.refused.enable = ジャーナルはこのストレージにバックアップできません。このストレージには、復旧キーを置き換えたときにジャーナルが手放したバックアップがあります。別のバケットまたはフォルダを選んでください。

journal.window.backup.copy.management.rotate.left.refused.hosted = ジャーナルはsol pbcが運営する以前の暗号化バックアップに戻れないか、そのバックアップを確認できませんでした。もう一度お試しください。それでもうまくいかない場合は、ヘルプを見てください。

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = 直近のバックアップ試行は不明です。

journal.window.backup.copy.management.status.labels.backup.history.note = これは過去の結果です。現在のバックアップの保存先に何があるかや、検証済みかどうかを確認するものではありません。

journal.window.backup.copy.management.status.labels.backup.history.unknown = 最後に成功したバックアップは不明です。

journal.window.backup.copy.management.status.labels.destination = バックアップの保存場所

journal.window.backup.copy.management.status.labels.disabled = オフ

journal.window.backup.copy.management.status.labels.enabled = オン

journal.window.backup.copy.management.status.labels.last.backup = 直近のバックアップ試行

journal.window.backup.copy.management.status.labels.last.prune = 最後の整理

journal.window.backup.copy.management.status.labels.last.prune.failed = 完了しませんでした

journal.window.backup.copy.management.status.labels.last.successful.backup = 最後に成功したバックアップ

journal.window.backup.copy.management.status.labels.last.verification = 最後の抜き取りチェック

journal.window.backup.copy.management.status.labels.not.available = まだ利用できません

journal.window.backup.copy.management.status.labels.not.yet = まだありません

journal.window.backup.copy.management.status.labels.retention = 残すコピーの数

journal.window.backup.copy.management.status.labels.setup = 復旧キーをセットアップ

journal.window.backup.copy.management.teardown.cancel.action = バックアップを残す

journal.window.backup.copy.management.teardown.confirm.action = バックアップを削除

journal.window.backup.copy.management.teardown.confirm.prompt = 確認のため「delete」と入力してください

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = 古い元のファイルがこのバックアップにしかないかどうかを確認できませんでした。削除する前に再確認し、このバックアップにしかない可能性のあるファイルが見つかった場合や、まだ確認できない場合は停止します。そうでない場合、この操作は暗号化バックアップを削除し、新しいバックアップを停止します。削除したバックアップがこの先戻ることはありません。ジャーナルはそのまま残ります。ここでこのバックアップを削除しても、サービスポータルの設定は変わりません。

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = この操作は暗号化バックアップを削除し、新しいバックアップを停止します。削除したバックアップがこの先戻ることはありません。ジャーナルはそのまま残ります。ここでこのバックアップを削除しても、サービスポータルの設定は変わりません。

journal.window.backup.copy.management.teardown.gate.unavailable.lead = 古い元のファイルがこのバックアップにしかないかどうかを確認できませんでした。削除する前に再確認し、このバックアップにしかない可能性のあるファイルが見つかった場合や、まだ確認できない場合は停止します。そうでない場合、この操作は暗号化バックアップを削除し、新しいバックアップを停止しますが、古いバージョンやロックされたコピーはストレージプロバイダー側で消去するまで残る場合があります。ジャーナルはそのまま残ります。

journal.window.backup.copy.management.teardown.gate.zero.lead = この操作は暗号化バックアップを削除し、新しいバックアップを停止しますが、古いバージョンやロックされたコピーはストレージプロバイダー側で消去するまで残る場合があります。ジャーナルはそのまま残ります。

journal.window.backup.copy.management.teardown.hosted.done = バックアップをオフにし、削除しました。暗号化バックアップはサービスポータルで管理します。

journal.window.backup.copy.management.teardown.restore.first.action = 先に古い元のファイルを復元

journal.window.backup.copy.offload.action.error = メディアのバックアップ移動でその処理を完了できませんでした。再試行し、また起きる場合はヘルプを見てください。

journal.window.backup.copy.offload.actions.check.preparation = 準備状況を確認

journal.window.backup.copy.offload.actions.disable = メディアのバックアップ移動をオフにする

journal.window.backup.copy.offload.actions.enable = メディアのバックアップ移動をオンにする

journal.window.backup.copy.offload.actions.prepare = コピーを準備

journal.window.backup.copy.offload.actions.restore.day = この日を復元

journal.window.backup.copy.offload.actions.review.originals = 元のファイルを確認

journal.window.backup.copy.offload.actions.save = 上限を保存

journal.window.backup.copy.offload.backup.only.label = バックアップのみに残っています

journal.window.backup.copy.offload.disable.note = 古い元のファイルを、外す対象として一覧に表示しなくなります。すでにバックアップにある古い元のファイルは、今ある場所にそのまま残ります。

journal.window.backup.copy.offload.enable.hint = バックアップの抜き取りチェックに通ったあと、古いメディアをどれだけジャーナルが動いているコンピューターから外せるか選びます。

journal.window.backup.copy.offload.help.budget.gb = バックアップ済みの古い元のファイルが外す対象として表示される前に、元のメディア（音声、動画、画面の画像）をジャーナルが動いているコンピューター上に残す容量の上限。

journal.window.backup.copy.offload.help.floor.gb = ジャーナルのドライブに残しておく空き容量の下限。

journal.window.backup.copy.offload.invalid.limits = 各上限に正の数を入力してから、もう一度保存してください。

journal.window.backup.copy.offload.labels.budget.gb = 元のメディアを残す容量の上限

journal.window.backup.copy.offload.labels.budget.short = 上限

journal.window.backup.copy.offload.labels.days = バックアップへ移動済みの日

journal.window.backup.copy.offload.labels.device.free = 空き容量

journal.window.backup.copy.offload.labels.device.total = 合計容量

journal.window.backup.copy.offload.labels.floor.gb = 空き容量の下限

journal.window.backup.copy.offload.labels.floor.short = 下限

journal.window.backup.copy.offload.labels.known = これまでの合計

journal.window.backup.copy.offload.labels.last.completed = 最後に完了

journal.window.backup.copy.offload.labels.last.offload = 最後のバックアップ移動

journal.window.backup.copy.offload.labels.last.restore = 最後の復元

journal.window.backup.copy.offload.labels.last.verify = 最後の抜き取りチェック

journal.window.backup.copy.offload.labels.raw.media = ジャーナルが動いているコンピューター上の元のメディア

journal.window.backup.copy.offload.labels.under.one.mb = 1 { $slot1 }未満

journal.window.backup.copy.offload.labels.under.one.mib = 1 { $slot1 }未満

journal.window.backup.copy.offload.messages.degraded = バックアップに入っている内容の控えの一部を読み取れませんでした。これらの日には、表示されているより多くのデータがある可能性があります。

journal.window.backup.copy.offload.messages.empty.days = バックアップへ移動したメディアはまだありません。

journal.window.backup.copy.offload.messages.incomplete = 一部のメディアの合計は利用できません。

journal.window.backup.copy.offload.messages.saved = 保存しました

journal.window.backup.copy.offload.not.ready = メディアのバックアップ移動を使う前に、暗号化バックアップをオンにして復旧キーを確認してください。

journal.window.backup.copy.offload.paused.enable.note = メディアのバックアップ移動をオンにするには、バックアップを再開してください。

journal.window.backup.copy.offload.paused.note = メディアのバックアップ移動はバックアップと一緒に一時停止中です。再開するまで、ジャーナルが動いているコンピューターからメディアが外に出ることはありません。

journal.window.backup.copy.offload.preparation.checking = 準備状況を確認しています…

journal.window.backup.copy.offload.preparation.failed = 準備の確認が必要です。直近のバックアップ移動の結果を見てください。

journal.window.backup.copy.offload.preparation.finished = 直近のバックアップ移動の結果と、対象の元のファイル候補を見てください。

journal.window.backup.copy.offload.preparation.pending = 最終結果は利用できません。もう一度確認してください。

journal.window.backup.copy.offload.preparation.unavailable = 今、準備状況を確認できません。別の処理を始める前にもう一度確認してください。

journal.window.backup.copy.offload.prepare.hint = 確認用に暗号化コピーを準備します。どの元のファイルを外すかは、元のファイル画面で選びます。

journal.window.backup.copy.offload.reason.unavailable = ここでは理由を表示できません。

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = 一部のファイルがどのバックアップに入っているか判別できないため、それらのファイルは復元されませんでした。

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = ジャーナルが使うキーではバックアップを開けませんでした。

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = バックアップがセットアップされていないため、何も復元できません。

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = バックアップを開けませんでした。

journal.window.backup.copy.offload.restore.reason.labels.failed = メディアの復元が完了する前に停止しました。

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = サービスポータルで暗号化バックアップがオンになっていないため、メディアの復元が停止しました。

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = メディアを復元する前に、ジャーナルが動いているコンピューターの空き容量を増やす必要があります。

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = バックアップに入っている内容の控えの一部を読み取れないため、何を復元すればよいか判別できません。

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = 以前のバージョンのジャーナルでバックアップへ移動したメディアのコピーを読み取れなかったため、復元されませんでした。

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = 以前のバージョンのジャーナルでバックアップへ移動したメディアをバックアップと照合できなかったため、復元されませんでした。

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = 以前のバージョンのジャーナルでバックアップへ移動したメディアのコピーが控えと一致しなかったため、復元されませんでした。

journal.window.backup.copy.offload.restore.reason.labels.locked = ジャーナルまたはバックアップが処理中のため、メディアの復元が停止しました。数分後に再試行し、また起きる場合はヘルプを見てください。

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = メディアの復元は完了しましたが、ファイルがまだ見つかりません。

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = その日に復元するものはありません。

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = 保存先にバックアップが見つかりませんでした。

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = このメディアの一部を戻す場所にすでに別のファイルがあるため、既存のファイルを残し、バックアップのコピーは復元されませんでした。

journal.window.backup.copy.offload.restore.reason.labels.restore.held = メディアの復元を進められませんでした。

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = 今回一部のメディアをジャーナルに戻せず、代わりに何も置かれませんでした。あとでもう一度お試しください。

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = 一部のファイルを録音や画面収録と照合できなかったため、それらのファイルは復元されませんでした。

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = 一部のファイルが属する録音や画面収録がもうジャーナルにないため、それらのファイルは復元されませんでした。

journal.window.backup.copy.offload.restore.reason.labels.timeout = バックアップの応答に時間がかかりすぎたため、メディアの復元が停止しました。

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = 復元したメディアがバックアップのチェックサムと一致しませんでした。

journal.window.backup.copy.offload.restore.report.dispositions.already.present = すでにジャーナルにあります

journal.window.backup.copy.offload.restore.report.dispositions.conflict = 既存のファイルを残しました

journal.window.backup.copy.offload.restore.report.dispositions.published = 復元済み

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = 未実行

journal.window.backup.copy.offload.restore.report.dispositions.unverified = 結果未確認

journal.window.backup.copy.offload.restore.report.files = ファイルの結果

journal.window.backup.copy.offload.restore.report.held = 引き続き要確認

journal.window.backup.copy.offload.result.labels.error = 失敗

journal.window.backup.copy.offload.result.labels.ok = 完了

journal.window.backup.copy.offload.result.labels.partial = 一部完了

journal.window.backup.copy.offload.result.labels.skipped = 実行されませんでした

journal.window.backup.copy.offload.result.labels.stalled = 完了できませんでした

journal.window.backup.copy.offload.result.labels.unknown = 結果を取得できません

journal.window.backup.copy.offload.stakes = このあとは、バックアップが古い日の唯一のコピーを保管します。復旧キーをなくすと、{ $slot1 }を含めて、誰も復元できません。

journal.window.backup.copy.offload.stakes.v2 = メディアのバックアップ移動を使うと、古い元のファイルが元のファイル画面に並びます。そこで承認するまで、ジャーナルが動いているコンピューターから外されるものは何もありません。承認したあとは、唯一のコピーは暗号化バックアップにあり、それを開けるのは復旧キーだけです。

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = メディアのバックアップ移動で、古い元のファイルをバックアップに追加できませんでした。

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = メディアのバックアップ移動を実行するには、最近成功した暗号化バックアップのコピーが必要です。

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = メディアのバックアップ移動を実行するには、暗号化バックアップのセットアップを完了する必要があります。

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = メディアのバックアップ移動で、バックアップの内容を確認できませんでした。

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = メディアのバックアップ移動で、バックアップを読み取れませんでした。

journal.window.backup.copy.offload.stall.reason.labels.locked = メディアのバックアップ移動はバックアップのメンテナンス完了待ちです。

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = 予期しない問題により、メディアのバックアップ移動が停止しました。

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = 前回のバックアップの抜き取りチェックに通りませんでした。次に通るまで、メディアのバックアップ移動は待機します。

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = メディアのバックアップ移動を始める前に、バックアップの抜き取りチェックに通る必要があります。

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = バックアップの抜き取りチェックの期限を過ぎています。メディアのバックアップ移動は、新しいチェックが行われるまで待機します。

journal.window.backup.copy.offload.stalled.lead = バックアップ移動を完了できませんでした。

journal.window.backup.copy.offload.title = メディアのバックアップ移動

journal.window.backup.copy.offload.unavailable.lead = 今、バックアップ移動の状態を読み取れません。

journal.window.backup.copy.offload.unsupported = このジャーナルではメディアのバックアップ移動は利用できません。

journal.window.backup.copy.offload.verification.integrity.failed = バックアップのコピーが整合性チェックに通りませんでした。破損している可能性があります。

journal.window.backup.copy.operation.reason.labels.auth.failed = その復旧キーではバックアップを開けませんでした。最初にキーを確認し、次に保存先の詳細を確認してください。

journal.window.backup.copy.operation.reason.labels.backup.busy = 別のバックアップタスクがすでに実行中です。しばらくしてからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.backup.changed = 実行中にバックアップまたはジャーナルの内容が変わったため、今回の試行では何も削除しませんでした。もう一度お試しください。

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = バックアップをオンにする前に復旧キーを確認してください。

journal.window.backup.copy.operation.reason.labels.backup.only.held = バックアップが一部メディアの唯一のコピーを保管しているため、バックアップは変更しませんでした。先にすべて復元してからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = ジャーナル内の録音や画面収録と照合できない古いメディアがあり、その唯一のコピーがバックアップにあります。そのため復元できず、バックアップは変更しませんでした。ジャーナルを移動またはコピーした場合は、見つからない日を戻してからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = 完了できませんでした。再試行し、また起きる場合はヘルプを見てください。

journal.window.backup.copy.operation.reason.labels.backup.paused = バックアップは一時停止中です。再開してからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.backup.running = バックアップタスクが実行中のため、何もオフにせず削除もしませんでした。完了を待ってからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = 新しい復旧キーへの変更が終わる前にバックアップのセットアップが変わったため、もう一度キーを置き換えても完了できません。「復旧キーを表示」を選んで新しいキーを保存し、古いキーも残してから、ヘルプを見てください。

journal.window.backup.copy.operation.reason.labels.backup.unavailable = バックアップサービスに接続できませんでした。開始してからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.backup.unread = メディアのバックアップ移動で何をバックアップに入れたかをジャーナル自身の控えから判別できず、バックアップの中身も調べられなかったため、今回の試行では何も削除しませんでした。再試行し、止まり続ける場合は接続とバックアップのストレージを確認してください。

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = ジャーナルは復元されましたが、その内容からは、からだのデータの履歴を再構築できませんでした。復元は確定していません。

journal.window.backup.copy.operation.reason.labels.broker.error = 暗号化バックアップが使える設定を返しませんでした。しばらくしてからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.broker.unreachable = 暗号化バックアップに接続できませんでした。接続を確認してからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.cleanup.pending = バックアップタスクが停止したか確認できませんでした。ほかのバックアップ操作は待機中です。

journal.window.backup.copy.operation.reason.labels.destination.changed = 実行中にバックアップの設定が変わったため、停止しました。もう一度お試しください。

journal.window.backup.copy.operation.reason.labels.destination.unsupported = バックアップの設定が不完全なため、ジャーナルから接続できず、バックアップは変更しませんでした。この問題についてヘルプを見てください。

journal.window.backup.copy.operation.reason.labels.expired = 承認に時間がかかりすぎました。もう一度お試しください。

journal.window.backup.copy.operation.reason.labels.failed = 完了できませんでした。再試行し、また起きる場合はヘルプを見てください。

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = サービスポータルで暗号化バックアップをオンにしてからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.incomplete = バックアップ操作が完了しませんでした。再試行できます。

journal.window.backup.copy.operation.reason.labels.integrity.failed = ジャーナルは復元されましたが、バックアップのコピーが整合性チェックに通りませんでした。破損している可能性があります。

journal.window.backup.copy.operation.reason.labels.integrity.unverified = ジャーナルは復元されましたが、その後の確認でバックアップが破損していないことを確認できませんでした。

journal.window.backup.copy.operation.reason.labels.invalid.config.value = 0以上の整数を入力してから、もう一度保存してください。

journal.window.backup.copy.operation.reason.labels.invalid.key = その復旧キーではバックアップを開けませんでした。保存したコピーからキーを入力し直してください。

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = 今のバックアップ設定の手順を終えてから、もう一度お試しください。

journal.window.backup.copy.operation.reason.labels.invalid.request.value = 保存先の詳細を確認してからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.journal.busy = ジャーナルへの別の変更がまだ実行中です。少し待ってからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.locked = 保存先が処理中です。しばらくしてからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.malformed = 応答を読み取れませんでした。ジャーナルをアップデートしてからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.missing.required.field = 必須の入力欄を入力してから、もう一度お試しください。

journal.window.backup.copy.operation.reason.labels.network.error = サービスポータルに接続できませんでした。接続を確認してからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = メディアのバックアップ移動でバックアップへ移した内容の控えが見つからないか、読み取れないため、バックアップは変更しませんでした。ジャーナルを移動またはコピーした場合は、healthフォルダを戻してからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = ジャーナルのパーソナルデータサーバーが復旧キーに依存しているため、復旧キーを置き換えられません。

journal.window.backup.copy.operation.reason.labels.portal.error = サービスポータルから使える応答がありませんでした。しばらくしてからもう一度お試しください。

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = 復旧キーと一致しませんでした。保存したコピーからキーを入力し直してください。

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = ジャーナルに保存されている復旧キーではこのバックアップを開けないため、ここでキーを置き換えられません。この問題についてヘルプを見てください。

journal.window.backup.copy.operation.reason.labels.repo.missing = その保存先にバックアップリポジトリが見つかりませんでした。

journal.window.backup.copy.operation.reason.labels.repository.unsupported = リポジトリは選んだ保存先の種類に合わせて{ $slot1 }または{ $slot2 }で始める必要があります（例: { $slot3 }や{ $slot4 }）。

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = 承認に時間がかかりすぎました。もう一度お試しください。

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = ジャーナルは復元されましたが、バックアップ設定を確認できませんでした。暗号化バックアップがオンになっていることを確認してください。

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = バックアップ一覧を読み取れなかったか、そのバックアップはもう一覧にありません。もう一度お試しください。

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = 複数のバックアップが一致したため、どれも復元されませんでした。もう一度お試しください。

journal.window.backup.copy.operation.reason.labels.storage.unreached = バックアップをオフにして削除する処理が停止し、今回の試行では何も削除しませんでした。再試行し、止まり続ける場合は接続とバックアップのストレージを確認してください。

journal.window.backup.copy.operation.reason.labels.teardown.not.started = バックアップをオフにして削除する処理を開始できませんでした。バックアップは変更していません。再試行し、まだ開始できない場合はヘルプを見てください。

journal.window.backup.copy.operation.reason.labels.teardown.partial = バックアップをオフにして削除する処理が途中で停止したため、一部またはすべてが削除された可能性があります。バックアップがまだオンの場合は、再試行して完了してください。また停止する場合はヘルプを見てください。

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = ジャーナルに付属のバックアッププログラムが使えないため、バックアップは変更していません。ジャーナルが動いているコンピューターを再起動してからもう一度お試しください。それでも解決しない場合は、ジャーナルを再インストールしてください。

journal.window.backup.copy.operation.reason.labels.teardown.unknown = オフにする処理がどこまで進んだか判別できないため、バックアップの一部またはすべてが削除された可能性があります。ジャーナルを再起動してから、もう一度バックアップ画面を開いてください。バックアップがまだオンの場合は、再試行して完了してください。

journal.window.backup.copy.operation.reason.labels.timeout = 保存先が時間内に応答しませんでした。しばらくしてからもう一度お試しください。

journal.window.backup.copy.phase.labels.cleanup.pending = バックアップの確認が必要です

journal.window.backup.copy.phase.labels.degraded = 復元済み、未検証

journal.window.backup.copy.phase.labels.done = 完了

journal.window.backup.copy.phase.labels.empty = まだセットアップされていません

journal.window.backup.copy.phase.labels.error = 完了できませんでした

journal.window.backup.copy.phase.labels.loading = 読み込んでいます…

journal.window.backup.copy.phase.labels.refused = 復元できませんでした

journal.window.backup.copy.phase.labels.restoring = ジャーナルを復元しています…

journal.window.backup.copy.phase.labels.rotating = 新しい復旧キーを作成しています…

journal.window.backup.copy.phase.labels.setting.up = バックアップをセットアップしています…

journal.window.backup.copy.phase.labels.tearing.down = 先に確認してからオフにしています…

journal.window.backup.copy.restore.expectation = 復元するデータが多いと、時間がかかる場合があります。実行中もこのページを開いたままにして構いません。

journal.window.backup.copy.restore.hosted.byo.desc = 自分で用意したストレージに、指定した認証情報で接続します。

journal.window.backup.copy.restore.hosted.choose.lane = 復元元の暗号化コピーはどこにありますか？

journal.window.backup.copy.restore.hosted.errors.auth.failed = その復旧キーではバックアップを開けませんでした。キーを確認して、もう一度サインインしてください。

journal.window.backup.copy.restore.hosted.errors.cancelled = 復元をキャンセルしました。再試行できます。

journal.window.backup.copy.restore.hosted.key.label = 復旧キー

journal.window.backup.copy.restore.hosted.key.reassurance = このジャーナルはキーを使用しますが、{ $slot1 }へ送ることは決してありません。

journal.window.backup.copy.restore.hosted.operated.desc = { $slot1 }が運営するストレージに、サービスポータル経由で接続します。

journal.window.backup.copy.restore.hosted.popup.preflight.failed = サインインウィンドウが開きませんでした。再試行し、ブラウザがブロックしていないか確認してください。

journal.window.backup.copy.restore.hosted.primary = サインインして復元 →

journal.window.backup.copy.restore.hosted.state.b = サービスポータルで復元を承認するのを待っています…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = 暗号化バックアップが停止してから30日経ったため、{ $slot1 }はそのコピーを削除しました。

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = { $slot1 }は使用したサインイン登録に対する暗号化コピーを保管していません。

journal.window.backup.copy.restore.hosted.status.retryable = 問題が発生しました。再試行できます。

journal.window.backup.copy.service.name = 暗号化バックアップ

journal.window.backup.copy.status.last.backup.never.run = ジャーナルが動いているコンピューターに完了したバックアップは残っていません

journal.window.backup.detail.bin.directory = 現在の実行ファイルが{ $bin_directory }ディレクトリ内にありません

journal.window.backup.detail.bin.parent = 現在の実行ファイルに親ディレクトリがありません

journal.window.backup.detail.package.root = パッケージのルートディレクトリが見つかりません

journal.window.backup.detail.path.line.break = ジャーナルのパスに改行が含まれています

journal.window.backup.erasure.paused.count = { $things_quantity ->
   *[other] 消去した項目{ $things }件が、再開するまでバックアップからの削除待ちです。
}

journal.window.backup.erasure.running.count = { $things_quantity ->
   *[other] 消去した項目{ $things }件をバックアップから削除しています…
}

journal.window.backup.history.details = このバックアップについて

journal.window.backup.link.label.backup.details.in.health = システム状態のバックアップ詳細 →

journal.window.backup.link.label.backup.details.in.status = 状態のバックアップ詳細 →

journal.window.backup.link.label.open.export = エクスポートを開く

journal.window.backup.linked.chronicle = chronicleがリンクされたフォルダになっているため、バックアップが停止しました。バックアップにその内容を含めることはできません。

journal.window.backup.linked.folders = 前回のバックアップでは、次のフォルダへのリンクは保存されましたが、フォルダの内容は含まれていません: { $folders }

journal.window.backup.notice.failure.auth.failed = ジャーナルのキーでは、保存先にあるバックアップを開けませんでした。バックアップ画面を開いて確認してください。

journal.window.backup.notice.failure.binding.invalid = ジャーナルと暗号化バックアップの紐付けが拒否されました。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.failure.broker.unreachable = 暗号化バックアップに接続できませんでした。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.failure.hosted.entitlement.inactive = サービスポータルで暗号化バックアップがオンになっていません。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.failure.locked = バックアップの保存先がバックアップのメンテナンスで処理中でした。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.failure.rclone.unavailable = ジャーナルが動いている場所で、暗号化バックアップに必要な部品が見つかりません。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.failure.repo.missing = バックアップの保存先にバックアップが見つかりませんでした。バックアップ画面を開いて確認してください。

journal.window.backup.notice.failure.repository.unsupported = バックアップ設定のリポジトリがストレージと一致しません。バックアップ画面を開いて変更してください。

journal.window.backup.notice.failure.restic.unavailable = ジャーナルが動いている場所で暗号化バックアップを実行できません。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.failure.timeout = 直近の試行がタイムアウトしました。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.failure.unknown = 直近の試行がエラーで停止しました。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.recovery.complete = 直近のバックアップ試行が完了しました。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.recovery.incomplete = 直近のバックアップ試行は完了しましたが、ジャーナルの一部を読み取れませんでした。詳細はバックアップ画面を開いて確認してください。

journal.window.backup.notice.title.cleared = バックアップが再び動作しています

journal.window.backup.notice.title.raised = バックアップの失敗が続いています

journal.window.backup.offload.capacity.suggested = おすすめ: { $suggested_size }

journal.window.backup.offload.days.show.all = { $days_quantity ->
   *[other] { $days }日すべてを表示
}

journal.window.backup.offload.restore.capacity.expectation = バックアップから{ $restore_size }を復元しています。データが多いと、時間がかかる場合があります。

journal.window.backup.offload.restore.day.accessible.name = この日を復元: { $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
   *[other] 復元したファイル: { $files }個 · ジャーナルが動いているコンピューターに追加: { $size }
}

journal.window.backup.offload.restore.step.again = バックアップからは何も削除していません。再試行し、また起きる場合はヘルプを見てください。

journal.window.backup.offload.restore.step.conflict = ジャーナル内のファイルが意図したものでない場合は、ヘルプを見てください。それまでは、バックアップをそのままにしておいてください。

journal.window.backup.offload.restore.step.keep = この問題についてヘルプを見てください。それまでは、バックアップをそのままにしておいてください。オフにしたり、保存先を変えたりしないでください。戻らなかったものの唯一のコピーがある可能性があります。

journal.window.backup.offload.restore.step.online = バックアップからは何も削除していません。ジャーナルが動いているコンピューターがオンラインであることを確認してから、もう一度お試しください。また起きる場合は、ヘルプを見てください。

journal.window.backup.offload.restore.step.portal = サービスポータルでオンにしてから、もう一度お試しください。暗号化バックアップが停止してから30日後に、sol pbcは保管しているバックアップを削除します。

journal.window.backup.offload.restore.step.restart = バックアップからは何も削除していません。ジャーナルを再起動してから、もう一度お試しください。また起きる場合は、ヘルプを見てください。

journal.window.backup.offload.restore.step.space = バックアップからは何も削除していません。ジャーナルが動いているコンピューターの空き容量を増やしてから、もう一度お試しください。また起きる場合は、ヘルプを見てください。

journal.window.backup.offload.restore.unreadable.file = バックアップから読み取れませんでした

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
   *[other] { $files }個のファイルをバックアップから読み取れませんでした。
}

journal.window.backup.offload.restore.unreadable.heading = すべてを復元できませんでした

journal.window.backup.offload.restore.unreadable.step = 「この日を復元」を選んで、もう一度お試しください。それでもすべて戻らない場合は、ヘルプを見てください。すべて戻るまでは、バックアップをそのままにしておいてください。オフにしたり、保存先を変えたりしないでください。戻らなかったものの唯一のコピーがある可能性があります。

journal.window.backup.offload.stopped.step.daily = バックアップ内のコピーが確認されるまで、元のファイルは外しません。毎日自動で再試行します。続く場合はヘルプを見てください。

journal.window.backup.offload.stopped.step.once = バックアップ内のコピーが確認されるまで、元のファイルは外しません。また起きる場合はヘルプを見てください。

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = ジャーナルのバックグラウンドサービスが動いていないため、バックアップを開始できません。ジャーナルが動いているコンピューターを再起動してからもう一度お試しください。続く場合はヘルプを見てください。

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = そこにバックアップをセットアップできませんでした。何も保存されていません。

journal.window.backup.response.backup.refusal.a.required.field.is.missing = 必須の入力欄が未入力です。

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = 復旧キーを確認するまで、バックアップをオンにできません。

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = バックアップはオフです

journal.window.backup.response.backup.refusal.detail.backup.is.off = バックアップはオフです

journal.window.backup.response.backup.refusal.detail.backup.is.paused = バックアップは一時停止中です

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = バックアップキーがありません

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = 先に保存先を設定してください

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = ホスト型バックアップには、変更できる保存先がありません

journal.window.backup.response.backup.refusal.detail.invalid.region = 無効なリージョンです

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = このジャーナルではメディアのバックアップ移動は利用できません

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = まだ復旧キーはありません

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = 何も保存されていません

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = 自分で用意したストレージへのバックアップがオンになっていません

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = リポジトリは保存先の種類名で始める必要があります

journal.window.backup.response.backup.refusal.detail.unsupported.backend = 対応していない保存先の種類です

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = その値の1つは使えませんでした。

journal.window.backup.response.backup.refusal.restore.couldn.t.start = 復元を開始できませんでした。

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = その操作は、現在の状態では利用できません。

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = その日は使えませんでした。

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = 復旧キーと一致しませんでした。

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = そのリクエストは完了しませんでした。

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = 別のリポジトリです。使うには変更を確認してください。

journal.window.backup.response.backup.refusal.that.s.already.your.destination = それはすでに保存先として設定されています。

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = 1つの値が無効なため、その設定を保存できませんでした。

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = 暗号化バックアップからの復元を準備できませんでした。

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = 暗号化バックアップからの復元が完了しませんでした。

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = このジャーナルはすでにsol pbcが運営する暗号化バックアップと紐付けられています。

journal.window.backup.response.backup.refusal.your.destination.changed.since = 確認後にバックアップの保存先が変わったため、何もオンにせず保存もしませんでした。

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = そこのバックアップはこのジャーナルのキーでは開けません

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = バックアップの保存先に接続でき、セットアップが必要です

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = バックアップリポジトリに接続できます

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = バックアップの保存先に接続できませんでした

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = リポジトリがロックされています。しばらくしてからもう一度お試しください

journal.window.backup.response.destination.result.message.repository.password.was.rejected = リポジトリのパスワードが拒否されました

journal.window.backup.response.destination.result.message.saved.without.being.checked = 保存しましたが、未確認です: バックアッププログラムが起動しませんでした

journal.window.backup.response.destination.result.message.the.destination.refused.access = 保存先がアクセスを拒否しました

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = 保存先が認証情報を拒否しました

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = この認証情報ではその名前のバケットを開けません

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = そこにすでにジャーナルのバックアップがあります

journal.window.backup.response.detail.missing.field = { $slot1 }{ $name }がありません

journal.window.backup.response.detail.missing.request.body = リクエスト本文がありません

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = ホスト型復元の受け渡しはすでに準備中です。

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = そのホスト型復元の受け渡しトークンは期限切れです。

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = そのホスト型復元の受け渡しトークンは無効です。

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = そのホスト型復元の受け渡しは、この手順の準備ができていません。

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = そのホスト型復元の受け渡しはもう最新ではありません。

journal.window.backup.response.offload.change.partial = メディアのバックアップ移動の変更を完了できませんでした。再試行する前に再読み込みしてください。

journal.window.backup.response.pause.message = バックアップは一時停止中です。先に再開してください。

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = B2バケットは、バケット全体のライフサイクルルールで削除しない限り、削除したファイルを非表示にするだけです。そのため、ルールを追加するか自分で削除するまで、このバックアップのコピーは残ります。

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = このバケットではファイルを削除されないようロックできるため、ロックが終了してそれらのバージョンを削除するか、プロバイダー自身のルールで削除されるまで、このバックアップのコピーは残ります。

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = ストレージが削除済みファイルを残すかどうか確認できなかったため、バケットのバージョニング、ライフサイクル、ロックの設定を確認して、このバックアップが消えていることを確かめてください。

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = ストレージが削除済みファイルの以前のバージョンを残すため、それらのバージョンを削除するか、プロバイダー自身のルールで削除されるまで、このバックアップのコピーはバケットに残ります。

journal.window.backup.response.tool.manifest.invalid = ジャーナルのインストールの一部が破損しています。再インストールしてください。

journal.window.backup.response.tool.manifest.missing = ジャーナルのインストールの一部が見つかりません。再インストールしてください。

journal.window.backup.response.tool.member.unreadable = ジャーナルのインストールの一部を読み取れませんでした。続く場合は再インストールしてください。

journal.window.backup.response.tool.package.mismatch = ジャーナルのインストールが一致していません。アップデートした直後なら再起動し、そうでなければ再インストールしてください。

journal.window.backup.response.tool.restart.update = アップデートを完了するには、ジャーナルを再起動してください。

journal.window.backup.response.tool.screen.ocr.unavailable = このコンピューターでは、画面の文字認識は利用できません。

journal.window.backup.response.tool.unsafe.path = ジャーナルのインストールの一部が想定された状態ではありません。再インストールしてください。

journal.window.backup.response.tool.unsupported.location = このジャーナルはインストール済みパッケージから実行されていないため、ファイルを確認できません。

journal.window.backup.response.tool.wrong.product = ここにインストールされているものはジャーナルではありません。ジャーナルを再インストールしてください。

journal.window.backup.response.tool.wrong.target = このジャーナルは別の種類のコンピューター向けにビルドされています。このコンピューター用のバージョンを再インストールしてください。

journal.window.backup.restored.aside = { $files_quantity ->
   *[other] ジャーナルを復元した際、録音や画面収録と照合できなかったファイル{ $files }個を別に取り分けました。戻したい録音や画面収録か、その後消去したもののコピーの可能性があります。
}

journal.window.backup.restored.aside.step = { $files_quantity ->
   *[other] 元に戻すか削除するには、ヘルプを見てください。
}

journal.window.backup.restored.aside.stored = { $files_quantity ->
   *[other] バックアップのストレージにもまだ残っている可能性があります。
}

journal.window.backup.restored.hide = 非表示にする

journal.window.backup.restored.untold = { $files_quantity ->
   *[other] ジャーナルを復元したとき、{ $files }個のファイルが戻りませんでした。意図的に削除したものかどうかは判別できません。探すにはヘルプを見て、手伝ってもらって探し終えるまで、バックアップのストレージを残しておいてください。そこにまだある可能性があります。
}

journal.window.backup.restored.untold.unknown = ジャーナルを復元したとき、見つからないファイルがあるかどうか確認できませんでした。探すにはヘルプを見て、手伝ってもらって探し終えるまで、バックアップのストレージを残しておいてください。そこにまだある可能性があります。

journal.window.backup.status.activity.active.label = { $operation_kind ->
    [setup] バックアップのセットアップ: 進行中
    [rotate] 復旧キーの変更: 進行中
    [stop] バックアップの停止: 進行中
    [restore] 復元: 進行中
    [prepare] コピーの準備: 進行中
   *[approve] アーカイブの承認: 進行中
}

journal.window.backup.status.activity.active.sentence = { $operation_kind ->
    [setup] バックアップのセットアップ: 進行中。
    [rotate] 復旧キーの変更: 進行中。
    [stop] バックアップの停止: 進行中。
    [restore] 復元: 進行中。
    [prepare] コピーの準備: 進行中。
   *[approve] アーカイブの承認: 進行中。
}

journal.window.backup.status.activity.cancelled.label = { $operation_kind ->
    [setup] バックアップのセットアップ: キャンセル済み
    [rotate] 復旧キーの変更: キャンセル済み
    [stop] バックアップの停止: キャンセル済み
    [restore] 復元: キャンセル済み
    [prepare] コピーの準備: キャンセル済み
   *[approve] アーカイブの承認: キャンセル済み
}

journal.window.backup.status.activity.cancelled.sentence = { $operation_kind ->
    [setup] バックアップのセットアップ: キャンセル済み。
    [rotate] 復旧キーの変更: キャンセル済み。
    [stop] バックアップの停止: キャンセル済み。
    [restore] 復元: キャンセル済み。
    [prepare] コピーの準備: キャンセル済み。
   *[approve] アーカイブの承認: キャンセル済み。
}

journal.window.backup.status.activity.cancelling.label = { $operation_kind ->
    [setup] バックアップのセットアップ: キャンセル中
    [rotate] 復旧キーの変更: キャンセル中
    [stop] バックアップの停止: キャンセル中
    [restore] 復元: キャンセル中
    [prepare] コピーの準備: キャンセル中
   *[approve] アーカイブの承認: キャンセル中
}

journal.window.backup.status.activity.cancelling.sentence = { $operation_kind ->
    [setup] バックアップのセットアップ: キャンセル中。
    [rotate] 復旧キーの変更: キャンセル中。
    [stop] バックアップの停止: キャンセル中。
    [restore] 復元: キャンセル中。
    [prepare] コピーの準備: キャンセル中。
   *[approve] アーカイブの承認: キャンセル中。
}

journal.window.backup.status.activity.cleanup.label = { $operation_kind ->
    [setup] バックアップのセットアップ: 整理待ち
    [rotate] 復旧キーの変更: 整理待ち
    [stop] バックアップの停止: 整理待ち
    [restore] 復元: 整理待ち
    [prepare] コピーの準備: 整理待ち
   *[approve] アーカイブの承認: 整理待ち
}

journal.window.backup.status.activity.cleanup.sentence = { $operation_kind ->
    [setup] バックアップのセットアップ: 整理待ち。
    [rotate] 復旧キーの変更: 整理待ち。
    [stop] バックアップの停止: 整理待ち。
    [restore] 復元: 整理待ち。
    [prepare] コピーの準備: 整理待ち。
   *[approve] アーカイブの承認: 整理待ち。
}

journal.window.backup.status.activity.completed.label = { $operation_kind ->
    [setup] バックアップのセットアップ: 完了
    [rotate] 復旧キーの変更: 完了
    [stop] バックアップの停止: 完了
    [restore] 復元: 完了
    [prepare] コピーの準備: 完了
   *[approve] アーカイブの承認: 完了
}

journal.window.backup.status.activity.degraded.label = { $operation_kind ->
    [setup] バックアップのセットアップ: 問題ありで完了
    [rotate] 復旧キーの変更: 問題ありで完了
    [stop] バックアップの停止: 問題ありで完了
    [restore] 復元: 問題ありで完了
    [prepare] コピーの準備: 問題ありで完了
   *[approve] アーカイブの承認: 問題ありで完了
}

journal.window.backup.status.activity.degraded.sentence = { $operation_kind ->
    [setup] バックアップのセットアップ: 問題ありで完了。
    [rotate] 復旧キーの変更: 問題ありで完了。
    [stop] バックアップの停止: 問題ありで完了。
    [restore] 復元: 問題ありで完了。
    [prepare] コピーの準備: 問題ありで完了。
   *[approve] アーカイブの承認: 問題ありで完了。
}

journal.window.backup.status.activity.failed.label = { $operation_kind ->
    [setup] バックアップのセットアップ: 完了できませんでした
    [rotate] 復旧キーの変更: 完了できませんでした
    [stop] バックアップの停止: 完了できませんでした
    [restore] 復元: 完了できませんでした
    [prepare] コピーの準備: 完了できませんでした
   *[approve] アーカイブの承認: 完了できませんでした
}

journal.window.backup.status.activity.failed.sentence = { $operation_kind ->
    [setup] バックアップのセットアップ: 完了できませんでした。
    [rotate] 復旧キーの変更: 完了できませんでした。
    [stop] バックアップの停止: 完了できませんでした。
    [restore] 復元: 完了できませんでした。
    [prepare] コピーの準備: 完了できませんでした。
   *[approve] アーカイブの承認: 完了できませんでした。
}

journal.window.backup.status.activity.refused.label = { $operation_kind ->
    [setup] バックアップのセットアップ: 開始できませんでした
    [rotate] 復旧キーの変更: 開始できませんでした
    [stop] バックアップの停止: 開始できませんでした
    [restore] 復元: 開始できませんでした
    [prepare] コピーの準備: 開始できませんでした
   *[approve] アーカイブの承認: 開始できませんでした
}

journal.window.backup.status.activity.refused.sentence = { $operation_kind ->
    [setup] バックアップのセットアップ: 開始できませんでした。
    [rotate] 復旧キーの変更: 開始できませんでした。
    [stop] バックアップの停止: 開始できませんでした。
    [restore] 復元: 開始できませんでした。
    [prepare] コピーの準備: 開始できませんでした。
   *[approve] アーカイブの承認: 開始できませんでした。
}

journal.window.backup.status.activity.subscription.label = { $operation_kind ->
    [setup] バックアップのセットアップ: サービスポータルでの完了待ち
    [rotate] 復旧キーの変更: サービスポータルでの完了待ち
    [stop] バックアップの停止: サービスポータルでの完了待ち
    [restore] 復元: サービスポータルでの完了待ち
    [prepare] コピーの準備: サービスポータルでの完了待ち
   *[approve] アーカイブの承認: サービスポータルでの完了待ち
}

journal.window.backup.status.activity.subscription.sentence = { $operation_kind ->
    [setup] バックアップのセットアップ: サービスポータルでの完了待ち。
    [rotate] 復旧キーの変更: サービスポータルでの完了待ち。
    [stop] バックアップの停止: サービスポータルでの完了待ち。
    [restore] 復元: サービスポータルでの完了待ち。
    [prepare] コピーの準備: サービスポータルでの完了待ち。
   *[approve] アーカイブの承認: サービスポータルでの完了待ち。
}

journal.window.backup.status.attempt.earlier.setup = 直近に残っている試行では、バックアップの保存に別の保存先または別の認証情報が使われました。

journal.window.backup.status.backup.off = バックアップはオフです。

journal.window.backup.status.backup.off.superseded = バックアップはオフです。ジャーナルの別のコピーが暗号化バックアップを引き継ぎました。

journal.window.backup.status.check.result.date.known.label = { $outcome ->
    [completed] 完了、{ $recorded_at }
    [failed] 失敗、{ $recorded_at }
    [never-recorded] 完了した試行は残っていません、{ $recorded_at }
   *[could-not-run] 実行できませんでした、{ $recorded_at }
}

journal.window.backup.status.check.result.date.known.sentence = { $outcome ->
    [completed] 完了、{ $recorded_at }。
    [failed] 失敗、{ $recorded_at }。
    [never-recorded] 完了した試行は残っていません、{ $recorded_at }。
   *[could-not-run] 実行できませんでした、{ $recorded_at }。
}

journal.window.backup.status.check.result.date.unknown.label = { $outcome ->
    [completed] 完了、日付不明
    [failed] 失敗、日付不明
    [never-recorded] 完了した試行は残っていません、日付不明
   *[could-not-run] 実行できませんでした、日付不明
}

journal.window.backup.status.check.result.date.unknown.sentence = { $outcome ->
    [completed] 完了、日付不明。
    [failed] 失敗、日付不明。
    [never-recorded] 完了した試行は残っていません、日付不明。
   *[could-not-run] 実行できませんでした、日付不明。
}

journal.window.backup.status.check.unfinished.date.known = { $recorded_at }に完了できませんでした

journal.window.backup.status.check.unfinished.date.unknown = 完了できませんでした（日付不明）

journal.window.backup.status.check.unfinished.weekly.date.known = { $recorded_at }に完了できませんでした。ジャーナルは毎週もう一度確認します。

journal.window.backup.status.check.unfinished.weekly.date.unknown = 完了できませんでした（日付不明）。ジャーナルは毎週もう一度確認します。

journal.window.backup.status.copy.setup = { $state ->
    [current] このコピーでは、バックアップの保存に現在の保存先と認証情報が使われました。
    [earlier] このコピーでは、バックアップの保存に別の保存先または別の認証情報が使われました。
   *[unknown] このコピーが現在の保存先と認証情報を使ったかどうか判別できません。
}

journal.window.backup.status.fact.last.check = 最後の抜き取りチェック

journal.window.backup.status.fact.last.success = 最後に成功したコピー

journal.window.backup.status.fact.latest.attempt = 直近の試行

journal.window.backup.status.fact.name = バックアップ

journal.window.backup.status.fact.off = オフ

journal.window.backup.status.fact.on = オン

journal.window.backup.status.fact.operation = 操作

journal.window.backup.status.last.attempt.completed.date = 最後のバックアップ完了: { $completed_at }。

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] 最後のバックアップ完了: { $completed_at }。次のバックアップ予定は{ $due_at }でしたが、まだ完了していません。
   *[ahead] 最後のバックアップ完了: { $completed_at }。次のバックアップ予定: { $due_at }。
}

journal.window.backup.status.last.attempt.completed.running = 最後のバックアップ完了: { $completed_at }。現在、バックアップを実行中です。

journal.window.backup.status.link.failing.guide = バックアップがうまくいかないとき

journal.window.backup.status.no.message = これにはエラーメッセージが保存されていません。

journal.window.backup.status.outcome.unknown = 不明

journal.window.backup.status.paused.label.date = 自分で一時停止、{ $paused_at }

journal.window.backup.status.paused.on.date = { $paused_at }にバックアップを一時停止しました。

journal.window.backup.status.schedule.configuration = { $state ->
    [scheduled] 自動バックアップはスケジュールされています。
    [off] 自動バックアップはスケジュールされていません。
   *[unknown] 自動バックアップのスケジュールは不明です。
}

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] 次のバックアップ予定は{ $due_at }でしたが、まだ完了していません。
   *[ahead] 次のバックアップ予定: { $due_at }。
}

journal.window.backup.status.schedule.running = 現在、バックアップを実行中です。

journal.window.backup.offload.counting.again = 集計日時: { $counted_at }。もう一度数えています。

journal.window.backup.status.step.check.cannot.finish = チェックを完了できていません。バックアップが破損しているという意味ではありませんが、この問題についてヘルプを見てください。

journal.window.backup.status.step.check.computer.online = ジャーナルが動いているコンピューターがオンラインであることを確認してください。オンラインであれば、ヘルプを見てください。

journal.window.backup.status.step.check.not.explained = 以前のバージョンのジャーナルはこのチェックが失敗した理由を保存していないため、バックアップが破損しているかどうかは分かりません。次の週次チェックに通ればこの警告は消えます。それでも残る場合は、ヘルプを見てください。

journal.window.backup.status.step.check.storage = ストレージまたは認証情報が変わった場合は、バックアップ画面で「保存先を変更」を選んでください。それ以外の場合は、ヘルプを見てください。

journal.window.backup.status.step.find.storage = バケットとフォルダがまだあることを確認してください。移動した場合は、バックアップ画面で「保存先を変更」を選んでください。なくなっている場合は、新しくセットアップする前にヘルプを見てください。

journal.window.backup.status.step.get.help = この問題についてヘルプを見てください。

journal.window.backup.status.step.key.is.kept = このキーはジャーナル自身が保管しています。復旧キーではないため、確認したり置き換えたりする必要はありません。この問題についてヘルプを見てください。

journal.window.backup.status.step.leave.damaged = チェックでバックアップのコピーに破損が見つかりました。この問題についてヘルプを見て、それまではバックアップをそのままにしておいてください。オフにしたり、保存先を変えたりしないでください。ジャーナルにまだあるものの別コピーを作るには、エクスポートしてください。

journal.window.backup.status.step.leave.replaced.storage = このチェックは以前使っていたストレージに対するものです。一部の古い元のファイルはそこにしかない可能性があるため、そのままにして、この問題についてヘルプを見てください。

journal.window.backup.status.step.link.again = これがジャーナルの古いコピーの場合は、そのコピーを停止し、紐付けないでください。そうでない場合は、バックアップ画面で「バックアップをセットアップ」を選び、もう一度紐付けてください。sol pbcが古いバックアップをもう保管していない場合は、新しいバックアップを作り始めます。紐付けがまた拒否される場合は、ヘルプを見てください。

journal.window.backup.status.step.moved.computer = ジャーナルを別のコンピューターに移動した場合は、ここでは何もする必要はありません。このコンピューターからバックアップしたい場合や、別のコピーに心当たりがない場合は、もう一度セットアップする前にヘルプを見てください。

journal.window.backup.status.step.reload = このページを再読み込みしてもう一度お試しください。続く場合はヘルプを見てください。

journal.window.backup.status.step.restart.computer = ジャーナルが動いているコンピューターを再起動してください。続く場合はヘルプを見てください。

journal.window.backup.status.step.stay.online = バックアップが完了するまでジャーナルをオンラインのままにしてください。それでもタイムアウトする場合は、ヘルプを見てください。

journal.window.backup.status.step.try.by.hand = バックアップ画面で「今すぐバックアップ」を選んで、もう一度お試しください。また起きる場合は、ヘルプを見てください。

journal.window.backup.status.step.turn.on.in.portal = そこでオンにすると、バックアップは自動で再開します。暗号化バックアップが停止してから30日後に、sol pbcは保管しているバックアップを削除します。

journal.window.backup.status.step.turn.on.in.portal.then.try = そこでオンにしてから、バックアップ画面で「今すぐバックアップ」を選んでください。暗号化バックアップが停止してから30日後に、sol pbcは保管しているバックアップを削除します。

journal.window.backup.status.step.wait = ジャーナルが自動で再試行します。続く場合はヘルプを見てください。

journal.window.backup.status.visible.text.technical.details = 技術的な詳細

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = ジャーナルの別のコピーが暗号化バックアップを引き継ぎました。

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = バックアップはオンです。直近の試行は不明です。

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = 現在、バックアップの状態を確認できません。

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = ジャーナルが動いているコンピューターから暗号化バックアップがストレージに接続できません。

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = ジャーナルが動いているコンピューターで暗号化バックアップを実行できません。

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = 暗号化バックアップに接続できませんでした。

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = バックアップに必要な設定を取得できませんでした。

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = サービスポータルで暗号化バックアップがオンになっていません。

journal.window.backup.status.window.explanation.it.ran.out.of.time = タイムアウトしました。

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = 自分で一時停止中、日付不明

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = ジャーナルの一部を読み取れなかったため、保存されたコピーは不完全です。

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = バックアップキーで保存先を開けませんでした。

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = バックアップは別のバックアップタスク、または中断されたタスクによってロックされていました。

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = バックアップツールは理由を示さずに停止しました。

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = バックアップツールがエラーで停止しました。

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = ジャーナルの控えでは、最後の抜き取りチェックにバックアップが通りませんでした。

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = ジャーナルの控えでは、直近のバックアップ試行は失敗しています。

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = ジャーナルの控えでは、直近のバックアップコピーは不完全です。

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = 理由は残っていません。

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = バックアップ設定のリポジトリが保存先の種類に合わせて{ $slot1 }または{ $slot2 }で始まっていないため、バックアップが停止しました。保存先を{ $slot3 }または{ $slot4 }で始まるリポジトリに変更してください

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = これはジャーナルに残っている結果であり、バックアップの新しいチェックではありません。

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = ジャーナルが動いているコンピューターは暗号化バックアップをセットアップしたり復元したりできません。

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = ジャーナルと暗号化バックアップの紐付けが拒否されました。

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = バックアップを一時停止しました。日付は不明です。

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = バックアップの保存先が見つかりませんでした。

journal.window.backup.storage.user.backend = 自分で用意したストレージ · { $storage_backend }

journal.window.backup.teardown.question.again = ジャーナルが見つけた内容が確認した内容と一致しないため、もう一度確認してください。バックアップにあるものの一部は、ほかのどこにもない可能性があります。今回の試行では何も削除しませんでした。

journal.window.backup.teardown.question.copies = { $files_quantity ->
   *[other] メディアのバックアップ移動が古い元のファイル{ $files }個（{ $details }）をバックアップにコピーしましたが、まだ残っている録音や画面収録と照合できません。
}

journal.window.backup.teardown.question.details.day = { $size }、{ $date }にアップロード

journal.window.backup.teardown.question.details.range = { $size }、{ $first }～{ $last }にアップロード

journal.window.backup.teardown.question.details.undated = { $size }、アップロード日不明

journal.window.backup.teardown.question.keep = バックアップを削除すると、これらもすべて削除されます。ジャーナルはバックアップからこれらを復元できないため、先にすべて復元しても守れません。残しておくには、バックアップを残してください。何も削除せずに新しいバックアップを止めるには、代わりにバックアップを一時停止してください。

journal.window.backup.teardown.question.lead = バックアップにあるものの一部はほかのどこにもない可能性があるため、確認のため停止しました。今回の試行では何も削除しませんでした。

journal.window.backup.teardown.question.others = { $backups_quantity ->
   *[other] バックアップのストレージには、ジャーナルが認識していないバックアップ{ $backups }個（{ $details }）もあります。
}

journal.window.backup.teardown.question.size.unknown = サイズ不明

journal.window.backup.teardown.question.unlooked = バックアップ全体を確認できなかったため、認識していないものがそこにある可能性があります。

journal.window.backup.verification.parts.checked = { $parts_quantity ->
   *[other] バックアップの{ $parts }個の部分のうち1個を確認しました。
}

journal.window.backup.verification.parts.checked.all = 今週はバックアップ全体を確認しました。

journal.window.backup.verification.passed = 確認したデータに問題は見つかりませんでした

journal.window.backup.visible.text.checking.backup.status = バックアップの状態を確認しています…

journal.window.backup.visible.text.loading.backup.settings = バックアップ設定を読み込んでいます…

journal.window.backup.visible.text.need.a.one.time.portable.zip = 継続的なバックアップの代わりに、1回限りの持ち運べるZIPが必要ですか？

journal.window.backup.visible.text.older.files.moved.off.this.computer = 古いファイルはジャーナルが動いているコンピューターから移動されました。フルバックアップにはまだそこにあるファイルも含まれます。

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = これが終わるまでバックアップは待ちます。このページを離れても構いません。

journal.window.content.action.heading = ### { $action }（{ $actor }）

journal.window.content.action.parameters = **パラメーター:**

journal.window.content.action.source = **ソース:** { $source }

journal.window.content.action.talent = **処理モジュール:** [{ $id }](/app/thinking/#runs/run/{ $id })

journal.window.content.action.time = **日時:** { $time }

journal.window.content.action.unknown = 不明

journal.window.content.activity.field.activity = - アクティビティ: { $value }

journal.window.content.activity.field.day = - 日付: { $value }

journal.window.content.activity.field.description = - 説明: { $value }

journal.window.content.activity.field.details = - 詳細: { $value }

journal.window.content.activity.field.facet = - 分野: { $value }

journal.window.content.activity.field.kind = - 種類: { $value }

journal.window.content.activity.field.level = - 最後に関わった区間のレベル: { $value }

journal.window.content.activity.field.time = - 時刻: { $value }

journal.window.content.activity.hidden = - 非表示: はい

journal.window.content.activity.omitted = このアクティビティに保存された内容の一部は、ここに収まりませんでした。すべての内容はアクティビティの項目にあります。

journal.window.content.activity.role.attendee = - 出席者: { $names }

journal.window.content.activity.role.camera = - カメラから: { $names }

journal.window.content.activity.role.heard = - 会話内: { $names }

journal.window.content.activity.role.mentioned = - 言及あり: { $names }

journal.window.content.activity.role.other = - 関わり: { $names }

journal.window.content.activity.role.photo = - 写真から: { $names }

journal.window.content.activity.role.visible = - 画面上に表示: { $names }

journal.window.content.activity.saved.relation = 保存された関連: { $value }

journal.window.content.activity.topics = トピック: { $topics }

journal.window.content.activity.untitled = 無題のアクティビティ

journal.window.content.body.attribution = { $source }に残っている内容

journal.window.content.body.attribution.from = { $source }に残っている内容（{ $by }から）

journal.window.content.body.attribution.values = { $attribution }: { $values }

journal.window.content.body.heading = ## { $source } { $kind }: { $label }

journal.window.content.body.kind.default = 体験

journal.window.content.body.span = { $start }～{ $end }

journal.window.content.browser.app.paused = solstoneアプリ一時停止中

journal.window.content.browser.context = 前後の内容: { $details }

journal.window.content.browser.duration.d = { $days }日

journal.window.content.browser.duration.dh = { $days }日{ $hours }時間

journal.window.content.browser.duration.h = { $hours }時間

journal.window.content.browser.duration.hm = { $hours }時間{ $minutes }分

journal.window.content.browser.duration.m = { $minutes }分

journal.window.content.browser.duration.s = { $seconds }秒

journal.window.content.browser.language = 言語: { $lang }

journal.window.content.browser.media.playing = メディア再生中

journal.window.content.browser.media.playing.muted = メディア再生中、ミュート中

journal.window.content.browser.page.default = ブラウザページ

journal.window.content.browser.tab.age = タブは{ $duration }以上開いています

journal.window.content.browser.tab.background = バックグラウンドのタブ

journal.window.content.browser.tab.front = 手前のタブ

journal.window.content.browser.tab.front.focused = 手前のタブ、ウィンドウにフォーカスあり

journal.window.content.browser.tab.front.unfocused = 手前のタブ、ウィンドウにフォーカスなし

journal.window.content.chat.speaker.assistant = アシスタント

journal.window.content.chat.speaker.human = 人間

journal.window.content.chat.speaker.unknown = 不明

journal.window.content.chat.speaker.you = 自分

journal.window.content.chat.turn = **{ $speaker }:** { $text }

journal.window.content.desktop.activity.field.app = アプリ: { $value }

journal.window.content.desktop.activity.field.app.id = アプリID: { $value }

journal.window.content.desktop.activity.field.capability = 機能: { $value }

journal.window.content.desktop.activity.field.cwd = 作業ディレクトリ: { $value }

journal.window.content.desktop.activity.field.end = 終了（ms）: { $value }

journal.window.content.desktop.activity.field.exe = 実行ファイル: { $value }

journal.window.content.desktop.activity.field.kind = 種類: { $value }

journal.window.content.desktop.activity.field.method = 方法: { $value }

journal.window.content.desktop.activity.field.pane.title = ペインのタイトル: { $value }

journal.window.content.desktop.activity.field.path = パス: { $value }

journal.window.content.desktop.activity.field.session = セッション: { $value }

journal.window.content.desktop.activity.field.start = 開始（ms）: { $value }

journal.window.content.desktop.activity.field.state = 状態: { $value }

journal.window.content.desktop.activity.field.status = ステータス: { $value }

journal.window.content.desktop.activity.field.stream = ストリーム: { $value }

journal.window.content.desktop.activity.field.title = タイトル: { $value }

journal.window.content.desktop.activity.field.url = URL: { $value }

journal.window.content.desktop.activity.field.window = ウィンドウ: { $value }

journal.window.content.desktop.activity.heading = デスクトップのアクティビティ

journal.window.content.document.absent = この書類に記載なし

journal.window.content.document.asset.unnamed = 名前のない資産

journal.window.content.document.detail.applies = 対象: { $value }

journal.window.content.document.detail.timing = 時期: { $value }

journal.window.content.document.party.unnamed = 名前のない当事者

journal.window.content.document.section.assets = 資産と財産

journal.window.content.document.section.conditions = 条件と発生事由

journal.window.content.document.section.dates = 重要な日付

journal.window.content.document.section.overview = 概要

journal.window.content.document.section.parties = 当事者と役割

journal.window.content.document.section.provisions = 主な条項

journal.window.content.document.section.summary = 要約

journal.window.content.entity.aka = **別名:** { $items }

journal.window.content.entity.description.none = *(説明はありません)*

journal.window.content.entity.name.unnamed = 名前なし

journal.window.content.entity.tags = **タグ:** { $items }

journal.window.content.entity.type.unknown = 不明

journal.window.content.event.created = **作成日:** { $date }

journal.window.content.event.heading.occurred = ### { $kind }: { $title }

journal.window.content.event.heading.planned = ### 予定された{ $kind }: { $title }

journal.window.content.event.participants.occurred = **参加者:** { $names }

journal.window.content.event.participants.planned = **参加予定者:** { $names }

journal.window.content.event.time.occurred = **発生日時:** { $start }

journal.window.content.event.time.occurred.range = **発生日時:** { $start }～{ $end }

journal.window.content.event.time.scheduled = **予定日時:** { $start }

journal.window.content.event.time.scheduled.range = **予定日時:** { $start }～{ $end }

journal.window.content.event.type.default = イベント

journal.window.content.import.attendees = 出席者: { $attendees }

journal.window.content.import.book.by = ## { $book }（著者: { $author }）

journal.window.content.import.book.unknown = 不明な本

journal.window.content.import.duration.min = { $minutes }分

journal.window.content.import.event.untitled = 無題の予定

journal.window.content.import.links = リンク: { $links }

journal.window.content.import.loc = 位置{ $location }

journal.window.content.import.location = 場所: { $location }

journal.window.content.import.note.line = メモ: { $content }

journal.window.content.import.note.untitled = 無題のメモ

journal.window.content.import.page = { $page }ページ

journal.window.content.import.tags = タグ: { $tags }

journal.window.content.objects.class.bird = 鳥

journal.window.content.objects.class.bottle = ボトル

journal.window.content.objects.class.bowl = ボウル

journal.window.content.objects.class.car = 車

journal.window.content.objects.class.cell.phone = スマートフォン

journal.window.content.objects.class.cup = カップ

journal.window.content.objects.class.laptop = ノートPC

journal.window.content.objects.class.person = 人

journal.window.content.objects.class.tie = ネクタイ

journal.window.content.objects.class.truck = トラック

journal.window.content.objects.class.tv = テレビ

journal.window.content.objects.count = { $name } ×{ $count }

journal.window.content.objects.line = **写っているもの:** { $summary }

journal.window.content.observation.observed = - { $content }（検出日: { $day }）

journal.window.content.possible.name = 名前の候補: { $name }

journal.window.content.protected.video.body = 受け取り（画面と音声）が一時停止している間に、{ $service }のウィンドウが約{ $duration }画面に表示されていました。

journal.window.content.protected.video.body.app = 受け取り（画面と音声）が一時停止している間に、{ $app }で{ $service }のウィンドウが約{ $duration }画面に表示されていました。

journal.window.content.protected.video.body.app.title = 受け取り（画面と音声）が一時停止している間に、{ $app }で「{ $title }」というタイトルの{ $service }のウィンドウが約{ $duration }画面に表示されていました。

journal.window.content.protected.video.body.title = 受け取り（画面と音声）が一時停止している間に、「{ $title }」というタイトルの{ $service }のウィンドウが約{ $duration }画面に表示されていました。

journal.window.content.protected.video.heading = ## 保護された動画: { $service }

journal.window.content.protected.video.minutes = { $quantity ->
   *[other] { $quantity }分
}

journal.window.content.raw.screen.category = **カテゴリ:** { $category }

journal.window.content.raw.screen.meeting = **会議**（{ $platform }）

journal.window.content.raw.screen.participants = **参加者:**

journal.window.content.raw.screen.share = **画面共有:**

journal.window.content.raw.screen.share.by = **{ $presenter }による画面共有:**

journal.window.content.raw.screen.unknown = 不明

journal.window.content.raw.screen.unknown.title = 不明

journal.window.content.screen.entities.heading = ## エンティティ

journal.window.content.screen.entities.none = 指定なし

journal.window.content.screen.entity.default = エンティティ

journal.window.content.workout.calories = { $kcal } kcal

journal.window.content.workout.distance = { $km } km

journal.window.content.workout.duration.h = { $hours }時間

journal.window.content.workout.duration.hm = { $hours }時間{ $minutes }分

journal.window.content.workout.duration.m = { $minutes }分

journal.window.content.workout.elapsed = 経過{ $duration }

journal.window.content.workout.elevation = 獲得標高{ $m } m

journal.window.content.workout.flag.commute = 通勤

journal.window.content.workout.flag.manual = 手動入力

journal.window.content.workout.heading = ## Stravaワークアウト: { $name }

journal.window.content.workout.hr.avg = 平均心拍数{ $avg } bpm

journal.window.content.workout.hr.avg.max = 平均心拍数{ $avg } bpm、最大{ $max } bpm

journal.window.content.workout.hr.max = 最大心拍数{ $max } bpm

journal.window.content.workout.more = Stravaのその他の項目:

journal.window.content.workout.moving = 移動{ $duration }

journal.window.content.workout.name.default = ワークアウト

journal.window.content.workout.power.avg = 平均パワー{ $avg } W

journal.window.content.workout.power.avg.weighted = 平均パワー{ $avg } W、加重{ $weighted } W

journal.window.content.workout.power.weighted = 加重パワー{ $weighted } W

journal.window.content.workout.recorded = Stravaに残っている内容: { $details }

journal.window.content.workout.started = { $time }開始

journal.window.items.action.clear.filter = フィルターを消去

journal.window.items.action.show.all = すべて表示

journal.window.items.audio.player.label = 録音音声

journal.window.items.count.pages = { $quantity ->
   *[other] { $count }ページ
}

journal.window.items.empty.action.import = インポートを開く

journal.window.items.empty.action.sources = ソース画面を開く

journal.window.items.empty.filter = そのフィルターに一致するものはここにはありません。

journal.window.items.empty.folder.kind.off = { $folder }では{ $kind }がオフです。そのデバイスのsolstoneアプリでこのフォルダに対してオンにしてください。

journal.window.items.empty.journal.body = フォルダ、インポート、デバイスからの書類、メモ、文字起こし、写真、スクリーンショットは、ジャーナルに入るとここに表示されます。

journal.window.items.empty.journal.heading = 種類ごとに見られるものはまだありません

journal.window.items.empty.kind = ジャーナルにはまだ{ $kind }がありません。

journal.window.items.empty.scope.kind = { $scope }からの{ $kind }はまだありません。

journal.window.items.empty.sub = { $sub }にはまだ何もありません。

journal.window.items.error.item = その項目を読み込めませんでした。

journal.window.items.error.list = 項目を読み込めませんでした。

journal.window.items.error.more = 追加の項目を読み込めませんでした。もう一度お試しください。

journal.window.backup.offload.storage.elsewhere = ジャーナルは{ $dates }の録音や画面収録の一部を、以前のストレージにバックアップしました。そのストレージは残しておいてください。保存先をそのストレージに戻せる場合は、そこからの復元を試せます。

journal.window.backup.offload.storage.unknown = { $dates }の録音や画面収録の一部がどのバックアップにあるか、ジャーナルが判別できません。わかるまで、以前のバックアップのストレージはすべて残しておいてください。

journal.window.backup.offload.storage.skipped = ジャーナルが以前のストレージにバックアップした録音や画面収録の一部が戻りませんでした。

journal.window.backup.offload.storage.restore = ジャーナルは、現在使っているバックアップにある録音や画面収録の復元を試みます。

journal.window.items.filter.label = 項目を絞り込む

journal.window.items.filter.placeholder = タイトル、ファイル、プレビューで絞り込む

journal.window.items.filters.toggle = フィルター

journal.window.items.filters.toggle.on = フィルター: オン

journal.window.items.import.generic = インポートしたファイル

journal.window.items.kind.documents = 書類

journal.window.items.kind.notes = メモ

journal.window.items.kind.photos = 写真

journal.window.items.kind.screenshots = スクリーンショット

journal.window.items.kind.transcripts = 文字起こし

journal.window.items.list.label = 項目一覧

journal.window.items.loading = 項目を読み込んでいます…

journal.window.items.loading.detail = 項目を読み込んでいます…

journal.window.items.notice.degraded = 現在、一部の項目を読み取れないため、この一覧は不完全な可能性があります。

journal.window.items.notice.scope.missing = そのフォルダまたはインポートはもう一覧にありません。

journal.window.items.photo.untitled = 写真

journal.window.items.reader.ai.description = 生成された説明

journal.window.items.reader.choose = ここで読む項目を選んでください。

journal.window.items.reader.close = 閉じる

journal.window.items.reader.imported = インポート日: { $day }

journal.window.items.reader.jump.to = 移動先

journal.window.items.reader.merged.fallback = この項目の複数の内容を分けられなかったため、まとめてここに表示しています。

journal.window.items.reader.no.description = この画像にはまだ説明が保存されていません。

journal.window.items.reader.open.day = 記憶画面で開く

journal.window.items.reader.open.photo.day = この日を開く

journal.window.items.reader.photo.text = 写真内のテキスト

journal.window.items.reader.screen.text = このスクリーンショットのテキスト

journal.window.items.reader.small.copy = 縮小コピー

journal.window.items.reader.truncated = この項目は大きいため、最初の部分だけを表示しています。残りは記憶画面で開いて見てください。

journal.window.items.response.error.invalid.item = その項目のアドレスは認識されませんでした。

journal.window.items.response.error.invalid.kind = その項目の種類は認識されませんでした。

journal.window.items.response.error.invalid.scope = そのソースフィルターは認識されませんでした。

journal.window.items.response.error.item.not.found = その項目はもうジャーナルにありません。

journal.window.items.response.error.owner.required = この画面はジャーナルの所有者のみ利用できます。

journal.window.items.retry = 再試行

journal.window.items.scope.all = すべて

journal.window.items.scope.group.folders = フォルダ

journal.window.items.scope.group.imports = インポート

journal.window.items.scope.label = ソース

journal.window.items.screenshot.untitled = スクリーンショット

journal.window.items.show.more = さらに表示（残り{ $remaining }件）

journal.window.items.show.newer = 新しいものを表示（残り{ $remaining }件）

journal.window.items.source.email = メール

journal.window.items.source.import = インポート

journal.window.items.source.obsidian = Obsidian

journal.window.items.source.photos = 写真

journal.window.items.source.recording = 録音

journal.window.items.source.screenshots = スクリーンショット

journal.window.items.sub.all = すべて

journal.window.items.sub.audio = 音声

journal.window.items.sub.devices = デバイス

journal.window.items.sub.folders = フォルダ

journal.window.items.sub.imported = インポート済み

journal.window.items.sub.obsidian = Obsidian

journal.window.items.sub.pdf = PDF

journal.window.items.sub.text = テキスト

journal.window.items.sub.text.transcripts = テキスト文字起こし

journal.window.items.sub.word.other = Wordほか

journal.window.items.subtitle = ジャーナル全体の書類、メモ、文字起こし、写真、スクリーンショット。

journal.window.items.tabs.kind.label = 項目の種類

journal.window.items.tabs.sub.label = 種類内で絞り込む

journal.window.items.title = 項目

journal.window.pin.offer.action.pin = { $view ->
    [body] からだのデータ画面を固定
    [map] マップを固定
    [speakers] 話者ページを固定
   *[other] { $view_name }を固定
}

journal.window.pin.offer.body.text = ジャーナルのからだのデータ画面に項目が入りました。

journal.window.pin.offer.experiences.text = ジャーナルに体験が入りました。

journal.window.pin.offer.import.apple.text = Apple Healthのエクスポートにより、からだのデータ画面に項目が追加されました。

journal.window.pin.offer.import.strava.text = Stravaのエクスポートにより、からだのデータ画面に項目が追加されました。

journal.window.pin.offer.items.text = 種類ごとに見られる項目がジャーナルに入りました。

journal.window.pin.offer.map.location.text = ジャーナルのマップに位置情報が入りました。

journal.window.pin.offer.map.text = ジャーナルのマップに場所が入りました。

journal.window.pin.offer.not.now = 今はしない

journal.window.pin.offer.open.body = からだのデータ画面を開く

journal.window.pin.offer.pinned = { $view ->
    [body] からだのデータ画面を固定しました。
    [map] マップを固定しました。
    [speakers] 話者ページを固定しました。
   *[other] { $view_name }を固定しました。
}

journal.window.pin.offer.speakers.named.text = ジャーナルの話者ページに声が入りました。

journal.window.pin.offer.speakers.text = ジャーナルの話者ページに名前の付いていない声が入りました。

journal.window.pin.offer.undo = 元に戻す

journal.window.status.report.failed = 状態レポートに失敗しました

journal.window.status.report.unavailable = 状態レポートは利用できません

journal.window.talent.pulse.body.unavailable = 最近のアクティビティを要約できませんでした。

journal.window.talent.pulse.gap.activities.read = { $facet }のアクティビティを読み込めませんでした: { $error }

journal.window.talent.pulse.gap.activity.empty = 完了したアクティビティに分野またはIDがありません: （なし）

journal.window.talent.pulse.gap.activity.id = 完了したアクティビティに分野またはIDがありません: { $activity }

journal.window.talent.pulse.gap.activity.missing = アクティビティの項目が見つかりません: { $facet }/{ $activity }

journal.window.talent.pulse.gap.awareness.current = 現在の状況の把握を読み取れませんでした: { $error }

journal.window.talent.pulse.gap.awareness.import = インポートの状況の把握を読み取れませんでした: { $error }

journal.window.talent.pulse.gap.day = 完了した項目に元の日付がありません

journal.window.talent.pulse.gap.recent = 最近のエンティティを読み取れませんでした: { $error }

journal.window.talent.pulse.gap.segment.id = 完了した区間に区間IDがありません

journal.window.talent.pulse.gap.segment.missing = 完了した区間{ $segment }が見つかりませんでした

journal.window.talent.pulse.gap.segment.summary = 区間{ $segment }のアクティビティ要約がありません

journal.window.talent.pulse.gap.sense.invalid = 区間{ $segment }の判定の根拠が無効です

journal.window.talent.pulse.gap.sense.limit = 区間{ $segment }の判定の根拠を読み取れませんでした: 判定の内容がコンテキスト上限を超えています

journal.window.talent.pulse.gap.sense.read = 区間{ $segment }の判定の根拠を読み取れませんでした: { $error }

journal.window.talent.pulse.title.unavailable = 要約は利用できません

journal.window.talent.story.line.message.owner = { $date }のメッセージでの発言: 「{ $quote }」

journal.window.talent.story.line.owner = 発言: 「{ $quote }」

journal.window.talent.story.message.agent = { $date }のメッセージでのエージェントの発言: 「{ $quote }」

journal.window.talent.story.message.owner = { $date }のメッセージでの自分の発言: 「{ $quote }」

journal.window.talent.story.notes.date.missing = メッセージの日付は利用できません

journal.window.talent.story.notes.date.missing.sender = { $sender } · メッセージの日付は利用できません

journal.window.talent.story.notes.heading = 画面のメモ（未検証）

journal.window.talent.story.notes.recorded = 日時: { $date }

journal.window.talent.story.notes.recorded.app = 日時: { $date } · { $app }

journal.window.talent.story.speech.named = { $name }の発言: 「{ $quote }」

journal.window.talent.story.speech.numbered = 話者{ $speaker }の発言: 「{ $quote }」

journal.window.talent.story.speech.owner = 自分の発言: 「{ $quote }」

journal.window.talent.story.speech.unknown = 未特定の話者の発言: 「{ $quote }」

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
   *[other] ジャーナルは{ $days }日分の録音や画面収録の一部を、以前のストレージにバックアップしました。そのストレージは残しておいてください。保存先をそのストレージに戻せる場合は、そこからの復元を試せます。
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
   *[other] { $days }日分の録音や画面収録の一部がどのバックアップにあるか、ジャーナルが判別できません。わかるまで、以前のバックアップのストレージはすべて残しておいてください。
}

journal.window.items.notice.degraded.days = { $days }の一部の項目を読み取れなかったため、この一覧は不完全な可能性があります。

journal.window.talent.story.speech.someone = 誰かの発言: 「{ $quote }」

journal.window.talent.story.speech.someone.more = { $said }「{ $quote }」
