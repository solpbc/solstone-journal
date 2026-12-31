journal.setup.installer.cleanup.failed = インストーラーの受け入れ判定のクリーンアップに失敗しました: { $error }

journal.setup.installer.control.timed.out = インストーラーの制御がタイムアウトしました

journal.setup.installer.control.unavailable = インストーラーの制御は利用できません

journal.setup.installer.directory.unavailable = インストーラーのディレクトリは利用できません

journal.setup.installer.exited = インストーラーは受け入れ判定の前に終了しました ({ $code })

journal.setup.installer.identity.unavailable = インストーラーの識別情報は利用できません

journal.setup.installer.job.authority = インストーラーのJob権限元は利用できません

journal.setup.installer.job.cleanup = インストーラーのJobクリーンアップに失敗しました: { $error }

journal.setup.installer.lease.busy = インストーラーのロックが使用中です

journal.setup.installer.process.identity.invalid = インストーラーのプロセス識別情報が無効です

journal.setup.installer.process.identity.unavailable = インストーラーのプロセス識別情報は利用できません

journal.setup.installer.process.observation.unavailable = インストーラーのプロセスの状態を確認できません

journal.setup.installer.registry.unavailable = インストーラーの登録情報は利用できません

journal.setup.installer.still.running = インストーラーはまだ実行中です

journal.setup.installer.stopped = インストーラーは停止しました

journal.setup.installer.timed.out = インストーラーの受け入れ判定がタイムアウトしました

journal.setup.installer.tree.not.reaped = プロセスツリーを回収できませんでした: { $reason }; survivors={ $survivors }

journal.setup.service.failed = サービスの起動に失敗しました (終了コード{ $status })

journal.setup.step.exit = ステップ{ $step }がコード{ $status }で終了しました

journal.setup.step.failed = ステップが失敗しました

journal.setup.step.timeout = ステップ{ $step }が{ $seconds }秒後にタイムアウトしました

journal.setup.step.warning = ステップの警告

journal.setup.welcome.body = 共有したものを{ $platform_name }アプリが受け取り、すべてジャーナルに入ります。

journal.setup.welcome.speech.waits = { $language }の音声をテキストにする機能はまだ準備ができていないため、録音はすべてジャーナルで待機します。この機能がジャーナルで使えるようになると、自動で文字起こしされます。

journal.setup.welcome.title = { $platform_name }へようこそ。

journal.window.describe.notification.blocked.chatgpt.not.eligible = このChatGPTアカウントは思考に使えません。思考ページで別のプロバイダーを選んでください

journal.window.describe.notification.blocked.chatgpt.sign.in.required = ChatGPTからサインアウトしています。思考ページでもう一度サインインしてください

journal.window.describe.notification.blocked.confidential.access.ended = コンフィデンシャル処理はこのジャーナルではオンになっていません。思考ページを開いて理由を確認してください

journal.window.describe.notification.blocked.provider.key.invalid = AIプロバイダーにキーが拒否されました。思考ページで確認してください

journal.window.describe.notification.blocked.provider.key.missing = AIプロバイダーにはキーが必要です。思考ページで追加してください

journal.window.describe.notification.blocked.title = 画面の説明を一時停止中

journal.window.location.day.area.unnamed = 近くに名前の付いた町がない地域（{ $area }）

journal.window.location.day.checkin = { $location }でのチェックイン（投稿時刻: { $time }）。

journal.window.location.day.empty = 位置情報は残っていますが、名前を付けられる位置の読み取りはありませんでした。

journal.window.location.day.heading = { $date }の位置情報

journal.window.location.day.instant = { $time }

journal.window.location.day.moment = { $date } { $clock }

journal.window.location.day.nearby.list = { $leading }と{ $last }の近く

journal.window.location.day.place.context = { $specific }、{ $broader }

journal.window.location.day.place.inside = { $inside }の{ $place }

journal.window.location.day.place.named = { $owner_name }（自分で名前を付けた場所）、{ $location }

journal.window.location.day.readings.area = { $quantity ->
       *[other] { $area }での位置の読み取り（{ $when }）: { $device }から{ $count }件。
    }

journal.window.location.day.readings.area.approximate = { $quantity ->
       *[other] { $area }でのおおよその位置（{ $when }）: { $device }から{ $count }件。
    }

journal.window.location.day.readings.unlocated = { $quantity ->
       *[other] 位置の読み取り（{ $when }）: { $device }から{ $count }件。
    }

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
       *[other] おおよその位置（{ $when }）: { $device }から{ $count }件。
    }

journal.window.location.day.stay = { $location }での滞在（{ $device }からの位置の読み取り{ $count }件をもとに、ジャーナルが算出）: 最初の読み取りは{ $first }、最後は{ $last }。

journal.window.location.day.visit = { $location }への訪問（{ $device }が報告）: { $arrival }、{ $departure }。

journal.window.mcp.owner.diagnostic.activity.path = アクティビティログを読み取れませんでした: { $error }

journal.window.mcp.owner.diagnostic.facet.id = 分野{ $name }に固定IDがありません。{ $command_solstone_journal_backfill_facet_ids }を実行してください

journal.window.mcp.owner.diagnostic.facet.read = 分野{ $name }を読み取れませんでした: { $error }

journal.window.mcp.owner.diagnostic.facet.unknown = 不明な分野: { $name }

journal.window.mcp.owner.diagnostic.facets.list = 宣言された分野を一覧表示できませんでした: { $error }

journal.window.mcp.owner.diagnostic.label.ascii.control = { $literal_ascii }制御バイトは使えません

journal.window.mcp.owner.diagnostic.label.boundary = ラベルの先頭と末尾は英数字にしてください

journal.window.mcp.owner.diagnostic.label.disallowed.byte = 使えるのは{ $literal_ascii }の英字、数字、スペース、「.」、「_」、「-」だけです

journal.window.mcp.owner.diagnostic.label.empty = ラベルは空にできません

journal.window.mcp.owner.diagnostic.label.too.long = ラベルは64バイト以下にしてください

journal.window.mcp.owner.diagnostic.oauth.binding.mismatch = { $literal_oauth }リクエストが紐付けられたトランザクションと一致しません

journal.window.mcp.owner.diagnostic.oauth.client.not.found = { $literal_oauth }クライアントが見つかりませんでした

journal.window.mcp.owner.diagnostic.oauth.code.expired = { $literal_oauth }認可コードの有効期限が切れています

journal.window.mcp.owner.diagnostic.oauth.directory = { $literal_mcp } { $literal_oauth }ディレクトリを準備できませんでした

journal.window.mcp.owner.diagnostic.oauth.entry.too.large = { $literal_oauth }保存先の項目がサイズの上限を超えています

journal.window.mcp.owner.diagnostic.oauth.invalid.grant = { $literal_oauth }グラントが無効です

journal.window.mcp.owner.diagnostic.oauth.invalid.token = { $literal_oauth }トークンが無効です

journal.window.mcp.owner.diagnostic.oauth.lock = { $literal_mcp } { $literal_oauth }保存先をロックできませんでした

journal.window.mcp.owner.diagnostic.oauth.malformed = { $literal_mcp } { $literal_oauth }保存先の形式が正しくありません

journal.window.mcp.owner.diagnostic.oauth.no.active.pairing = 有効なペアリングコードがありません

journal.window.mcp.owner.diagnostic.oauth.pairing.locked = ペアリングコードはロック中です

journal.window.mcp.owner.diagnostic.oauth.pairing.mismatch = ペアリングコードが無効です

journal.window.mcp.owner.diagnostic.oauth.permission = 選択した権限を保存できませんでした

journal.window.mcp.owner.diagnostic.oauth.quota = { $literal_oauth }保存先の上限に達しました

journal.window.mcp.owner.diagnostic.oauth.randomness = { $literal_oauth }に必要な乱数を十分に取得できませんでした

journal.window.mcp.owner.diagnostic.oauth.read = { $literal_mcp } { $literal_oauth }保存先を読み取れませんでした

journal.window.mcp.owner.diagnostic.oauth.refresh.reused = { $literal_oauth }リフレッシュトークンが再利用されました

journal.window.mcp.owner.diagnostic.oauth.state.too.large = { $literal_oauth }保存先がサイズの上限を超えています

journal.window.mcp.owner.diagnostic.oauth.transaction.exhausted = { $literal_oauth }認可トランザクションが上限に達しました

journal.window.mcp.owner.diagnostic.oauth.transaction.expired = { $literal_oauth }認可トランザクションの有効期限が切れています

journal.window.mcp.owner.diagnostic.oauth.transaction.not.found = { $literal_oauth }認可トランザクションが見つかりませんでした

journal.window.mcp.owner.diagnostic.oauth.unsupported.schema = { $literal_mcp } { $literal_oauth }保存先のスキーマは対応していません

journal.window.mcp.owner.diagnostic.oauth.write = { $literal_mcp } { $literal_oauth }保存先に書き込めませんでした

journal.window.mcp.owner.diagnostic.permission.agent.state.fault = エージェントの状態が一時停止中かどうかを確認できませんでした

journal.window.mcp.owner.diagnostic.permission.connection.not.found = 接続が見つかりません: { $key }

journal.window.mcp.owner.diagnostic.permission.directory = 権限ディレクトリを準備できませんでした: { $error }

journal.window.mcp.owner.diagnostic.permission.invalid.connection.key = 接続キーの形式が無効です: { $key }

journal.window.mcp.owner.diagnostic.permission.lock = 権限の保存先をロックできませんでした: { $error }

journal.window.mcp.owner.diagnostic.permission.malformed = { $path }の権限データの形式が正しくありません: { $reason }

journal.window.mcp.owner.diagnostic.permission.read = { $path }の権限データを読み取れませんでした: { $error }

journal.window.mcp.owner.diagnostic.permission.unsupported.schema = { $path }のスキーマバージョン{ $schema }は対応していません

journal.window.mcp.owner.diagnostic.permission.write = 権限データを書き込めませんでした: { $error }

journal.window.mcp.owner.diagnostic.token.directory = { $literal_mcp }トークンディレクトリを準備できませんでした: { $error }

journal.window.mcp.owner.diagnostic.token.duplicate.label = ラベル{ $label }のBearerトークンはすでにあります

journal.window.mcp.owner.diagnostic.token.invalid.label = トークンのラベルが無効です: { $error }

journal.window.mcp.owner.diagnostic.token.invalid.token = Bearerトークンが無効です

journal.window.mcp.owner.diagnostic.token.lock = { $literal_mcp }トークンの保存先をロックできませんでした: { $error }

journal.window.mcp.owner.diagnostic.token.malformed = { $literal_mcp }トークンの保存先の形式が正しくありません: { $path }

journal.window.mcp.owner.diagnostic.token.not.found = ラベル{ $label }のBearerトークンはありません

journal.window.mcp.owner.diagnostic.token.randomness = Bearerトークンに必要な乱数を十分に取得できませんでした

journal.window.mcp.owner.diagnostic.token.read = { $path }を読み取れませんでした: { $error }

journal.window.mcp.owner.diagnostic.token.unsupported.schema = { $literal_mcp }トークンの保存先はスキーマ{ $schema }に対応していません: { $path }

journal.window.mcp.owner.diagnostic.token.write = { $literal_mcp }トークンの保存先に書き込めませんでした: { $error }

journal.window.more.agents.count = { $quantity ->
       *[other] { $count }件接続済み
    }

journal.window.more.coverage.start = { $date }から

journal.window.more.dock.pins = 下部のバーには、最初に固定した2つの画面が表示されます。

journal.window.more.entities.count = { $quantity ->
       *[other] { $count }件保管
    }

journal.window.more.field.label.filter.views = 画面を絞り込む

journal.window.more.field.placeholder.type.to.filter.views = 入力して画面を絞り込む

journal.window.more.group.runs = 動かす

journal.window.more.group.shape = 整える

journal.window.more.imports.count = { $quantity ->
       *[other] インポート{ $count }件
    }

journal.window.more.items.count = { $quantity ->
       *[other] 項目{ $count }件
    }

journal.window.more.page.heading.more = その他

journal.window.more.pin.status.action.pin = { $view ->
        [agents] エージェントをサイドレールに固定
        [activities] アクティビティをサイドレールに固定
        [backup] バックアップをサイドレールに固定
        [body] からだのデータをサイドレールに固定
        [curation] 候補をサイドレールに固定
        [entities] エンティティをサイドレールに固定
        [health] 状態をサイドレールに固定
        [home] 今日をサイドレールに固定
        [import] インポートをサイドレールに固定
        [map] 地図をサイドレールに固定
        [more] その他をサイドレールに固定
        [network] ネットワークをサイドレールに固定
        [search] 検索をサイドレールに固定
        [settings] 設定をサイドレールに固定
        [sources] ソースをサイドレールに固定
        [speakers] 話者をサイドレールに固定
        [stats] 統計をサイドレールに固定
        [support] サポートをサイドレールに固定
        [thinking] 思考をサイドレールに固定
        [transcripts] 文字起こしをサイドレールに固定
        [year] 年をサイドレールに固定
       *[other] { $view_name }をサイドレールに固定
    }

journal.window.more.pin.status.action.unpin = { $view ->
        [agents] エージェントの固定を解除
        [activities] アクティビティの固定を解除
        [backup] バックアップの固定を解除
        [body] からだのデータの固定を解除
        [curation] 候補の固定を解除
        [entities] エンティティの固定を解除
        [health] 状態の固定を解除
        [home] 今日の固定を解除
        [import] インポートの固定を解除
        [map] 地図の固定を解除
        [more] その他の固定を解除
        [network] ネットワークの固定を解除
        [search] 検索の固定を解除
        [settings] 設定の固定を解除
        [sources] ソースの固定を解除
        [speakers] 話者の固定を解除
        [stats] 統計の固定を解除
        [support] サポートの固定を解除
        [thinking] 思考の固定を解除
        [transcripts] 文字起こしの固定を解除
        [year] 年の固定を解除
       *[other] { $view_name }の固定を解除
    }

journal.window.more.review.count = { $quantity ->
       *[other] 要確認{ $count }件
    }

journal.window.more.suggestions.pending = 要確認:{ $slot1 }{ $count }件

journal.window.more.text.no.devices.yet = デバイスはまだありません

journal.window.more.text.none.yet = まだありません

journal.window.more.text.not.set.up.yet = まだセットアップされていません

journal.window.more.text.nothing.to.review = 確認するものはありません

journal.window.more.text.nothing.yet = まだありません

journal.window.more.tiles.state.counts = { $quantity ->
       *[other] タイル{ $count }個
    }

journal.window.more.tiles.state.empty = まだありません

journal.window.more.tiles.state.suggested = { $quantity ->
       *[other] 待機中{ $count }個
    }

journal.window.more.tiles.state.updates = { $quantity ->
       *[other] アップデート{ $count }件
    }

journal.window.more.tooltip.always.in.the.side.rail = 常にサイドレールに表示

journal.window.more.unfinished.heading = 続きから再開

journal.window.more.unfinished.position = { $at }/{ $of }

journal.window.more.visible.text.couldn.t.save.that.try.again = 保存できませんでした。もう一度お試しください。

journal.window.more.visible.text.every.view.your.journal.has.what = ジャーナルのすべての画面: それぞれが何を示し、内容がどこから来ているか。

journal.window.more.visible.text.no.views.match.that = 一致する画面はありません。

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = ジャーナルが残しているものを修正して整理

journal.window.more.window.explanation.set.it.up.and.keep.it = セットアップして動かし続ける

journal.window.more.window.explanation.what.your.journal.keeps = ジャーナルが残しているもの

journal.window.more.window.explanation.your.days.as.your.journal.holds = ジャーナルが保管している日々の内容

journal.window.speakers.accessible.name.apply.assignment = 割り当てを適用

journal.window.speakers.accessible.name.apply.correction = 修正を適用

journal.window.speakers.accessible.name.assign.speaker = 話者を割り当て

journal.window.speakers.accessible.name.correct.attribution = 話者の割り当てを修正

journal.window.speakers.accessible.name.dismiss = 閉じる

journal.window.speakers.accessible.name.find.a.voice.by.name = 名前で声を検索

journal.window.speakers.accessible.name.segments = 区間

journal.window.speakers.accessible.name.sort.voices = 声を並べ替え

journal.window.speakers.attribution.attribution.response.a.required.field.is.missing = 必須の入力欄が未入力です。

journal.window.speakers.attribution.attribution.response.detail.attribution.is.not.medium.confidence = 話者判定の信頼度が中ではありません

journal.window.speakers.attribution.attribution.response.detail.choose.two.different.speakers = 異なる2人の話者を選んでください。

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.hidden = エンティティ「{ $speaker }」は非表示です

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.not.a.person = エンティティ「{ $speaker }」は人ではありません。非表示になっていない既存の人を選んでください。

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.not.found = エンティティ「{ $speaker }」が見つかりませんでした

journal.window.speakers.attribution.attribution.response.detail.invalid.day.format = 日付の形式が無効です

journal.window.speakers.attribution.attribution.response.detail.invalid.segment.key.or.stream = 区間キーまたはストリームが無効です

journal.window.speakers.attribution.attribution.response.detail.invalid.stream = ストリームが無効です

journal.window.speakers.attribution.attribution.response.detail.invalid.stream.layout = ストリームのレイアウトが無効です

journal.window.speakers.attribution.attribution.response.detail.missing.required.fields = 必須の入力欄が未入力です

journal.window.speakers.attribution.attribution.response.detail.no.data.provided = データがありません

journal.window.speakers.attribution.attribution.response.detail.no.speaker.labels.found = 話者ラベルが見つかりません

journal.window.speakers.attribution.attribution.response.detail.pick.a.different.sentence.with.an = 埋め込みベクトルのある別の文を選んでください。

journal.window.speakers.attribution.attribution.response.detail.pick.a.sentence.without.a.speaker = 話者が割り当てられていない文を選んでください。

journal.window.speakers.attribution.attribution.response.detail.regex.input.was.not.a.string = 正規表現の入力が文字列ではありませんでした

journal.window.speakers.attribution.attribution.response.detail.request.body.must.be.a.json = リクエスト本文はJSONオブジェクトにしてください

journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found = 文の埋め込みベクトルが見つかりません

journal.window.speakers.attribution.attribution.response.detail.sentence.has.no.speaker.assignment.yet = この文にはまだ話者が割り当てられていません

journal.window.speakers.attribution.attribution.response.detail.sentence.not.found.in.labels = ラベル内に文が見つかりません

journal.window.speakers.attribution.attribution.response.detail.source.was.not.a.string = ソースが文字列ではありませんでした

journal.window.speakers.attribution.attribution.response.detail.unknown.owner.contamination.reason.reason = 自分の声の混入理由が認識できません:{ $slot1 }{ $reason }

journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and = 有効な日付、ストリーム、区間を指定してから、文を選んでください。

journal.window.speakers.attribution.attribution.response.detail.use.one.file.name.without.a = パスを含めず、ファイル名だけを指定してください

journal.window.speakers.attribution.attribution.response.one.of.those.values.couldn.t = その値の1つは使えませんでした。

journal.window.speakers.attribution.attribution.response.source.name.is.invalid = ソース名が無効です。

journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied = この文は適用できる状態ではないため、変更を適用できませんでした。

journal.window.speakers.attribution.attribution.response.that.day.couldn.t.be.used = その日は使えませんでした。

journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be = そのJSONリクエストを読み取れませんでした。

journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish = そのリクエストは完了しませんでした。

journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in = そのリクエストにはデータがありませんでした。

journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t = その区間またはストリームは使えませんでした。

journal.window.speakers.attribution.attribution.response.that.sentence.couldn.t.be.found = その文が見つかりませんでした。ページを再読み込みしてみてください。

journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run = 自分の声のセットアップが終わるまで、その話者コマンドは実行できません。

journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run = 設定された所有者のアイデンティティに確認が必要なため、その話者コマンドを実行できませんでした。

journal.window.speakers.attribution.attribution.response.that.speaker.command.didn.t.finish = その話者コマンドは完了しませんでした。

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.found = その話者が見つかりませんでした。

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used = その話者は非表示のため使えませんでした。

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used.variant2 = その話者は人ではないため使えませんでした。

journal.window.speakers.attribution.attribution.response.that.speaker.review.couldn.t.be = その話者の確認画面を読み込めませんでした。

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved = 自分の声と似すぎているため、その声は保存できませんでした。

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved.variant2 = 自分の声の参照データに確認が必要なため、その声は保存できませんでした。

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.updated = 現在、その声は処理中のため更新できません。少し待ってからもう一度お試しください。

journal.window.speakers.attribution.attribution.response.those.speaker.attributions.couldn.t.be = 現在、その話者の割り当ては処理中のため更新できません。少し待ってからもう一度お試しください。

journal.window.speakers.button.label.all = すべて

journal.window.speakers.button.label.confirm = 確認 ✓

journal.window.speakers.button.label.corrections = 修正

journal.window.speakers.button.label.load.more.segments = さらに区間を読み込む

journal.window.speakers.button.label.look.for.new.voices = 名前のない声を探す

journal.window.speakers.button.label.needs.review = 要確認

journal.window.speakers.button.label.show.sentences.and.details = 文と詳細を表示

journal.window.speakers.cli.owner.candidate.guidance = これが自分の声であれば、この候補を確定してください。

journal.window.speakers.cli.suggest.candidate.pair = 話者の候補ペア: 類似度{ $similarity } (発話区間{ $source_intervals }件対{ $target_intervals }件)

journal.window.speakers.cli.suggest.empty = 話者の整理の提案はありません。

journal.window.speakers.cli.suggest.import.linkable = { $meetings_quantity ->
       *[other]
        関連付け可能: { $name } ({ $entity_id })、会議{ $meetings }件で言及
          日付: { $days }
    }

journal.window.speakers.cli.suggest.low.confidence = 信頼度が低い項目の確認: { $day }/{ $segment_key } ({ $total }件中{ $medium }件のラベルが中または未解決)

journal.window.speakers.confidence.accessible = { $confidence ->
        [high] 信頼度: 高
       *[medium] 信頼度: 中
    }

journal.window.speakers.confidence.label = { $confidence ->
        [high] 高
       *[medium] 中
    }

journal.window.speakers.copy.action.not.now = 今はしない

journal.window.speakers.copy.action.retry = 再試行

journal.window.speakers.copy.action.set.aside = 別に取り分ける

journal.window.speakers.copy.action.who.is.this = これは誰ですか？

journal.window.speakers.copy.anchor = ジャーナル内

journal.window.speakers.copy.anchor.has.voice = ジャーナル内 · 声はすでに登録済み

journal.window.speakers.copy.check.name.error = この名前を確認できませんでした。もう一度お試しください。

journal.window.speakers.copy.correct.scope = この行は修正済みです。

journal.window.speakers.copy.discovery.error = 現在、名前のない声を探せません。

journal.window.speakers.copy.exit.not.person = 人ではない

journal.window.speakers.copy.exit.off.list = この声をリストから外す

journal.window.speakers.copy.filter.by.prefix = 絞り込み:

journal.window.speakers.copy.filter.no.segments.today = この日にこの話者の区間はありません

journal.window.speakers.copy.grid.activity.one = 個の区間（確認対象なし）

journal.window.speakers.copy.grid.activity.other = 個の区間（確認対象なし）

journal.window.speakers.copy.grid.body = 名前か確認がまだ必要な行がある日

journal.window.speakers.copy.grid.title = 確認が必要な区間

journal.window.speakers.copy.grid.unit.none = 静かな日

journal.window.speakers.copy.grid.unit.one = 個の確認が必要な区間

journal.window.speakers.copy.grid.unit.other = 個の確認が必要な区間

journal.window.speakers.copy.keep.separate.confirm = はい、別の人です

journal.window.speakers.copy.load.error = この声を読み込めませんでした。もう一度お試しください。

journal.window.speakers.copy.near.match.band = すでにジャーナルにいますか？

journal.window.speakers.copy.not.person.off.list.done = わかりました。人ではないものとして、この声はリストから外しました。さらに何度も現れると、リストに戻ります。

journal.window.speakers.copy.off.list.done = この声はリストから外しました。さらに何度も現れると、リストに戻ります。

journal.window.speakers.copy.overview.card.last.heard.prefix = ジャーナルでの最後の登場

journal.window.speakers.copy.overview.card.samples.label = サンプル

journal.window.speakers.copy.overview.card.segments.label = 区間

journal.window.speakers.copy.overview.card.streams.prefix = ストリーム

journal.window.speakers.copy.overview.cohesion.labels.item1 = 学習中

journal.window.speakers.copy.overview.cohesion.labels.item2 = 初期

journal.window.speakers.copy.overview.cohesion.labels.item3 = 向上中

journal.window.speakers.copy.overview.cohesion.labels.item4 = 良好

journal.window.speakers.copy.overview.cohesion.labels.item5 = 高精度

journal.window.speakers.copy.overview.cohesion.labels.item6 = 安定

journal.window.speakers.copy.overview.cohesion.unmeasured = まだ測定されていません

journal.window.speakers.copy.overview.known.voices.empty = ほかの人の声はまだ学習されていません。同じ声がいくつかの区間に現れると、その人がここに表示されます。どの区間でも手動で声にタグを付けられます。

journal.window.speakers.copy.overview.known.voices.header = 知っている声

journal.window.speakers.copy.overview.known.voices.quality.hint = 点は、保存されたサンプル同士がどれだけ似ているかを示します。

journal.window.speakers.copy.overview.known.voices.sorts.item1 = 最近順

journal.window.speakers.copy.overview.known.voices.sorts.item2 = サンプル数順

journal.window.speakers.copy.overview.known.voices.sorts.item3 = 名前順

journal.window.speakers.copy.overview.new.voices.header = 名前のない声

journal.window.speakers.copy.overview.owner.build.from.tags.label = 自分の声を保存

journal.window.speakers.copy.overview.owner.built.prefix = 作成

journal.window.speakers.copy.overview.owner.built.unknown = 不明

journal.window.speakers.copy.overview.owner.cohesion.label = 一貫性

journal.window.speakers.copy.overview.owner.help.label = 自分の声を教える

journal.window.speakers.copy.overview.owner.progress.unknown = 学習の進行状況は利用できません

journal.window.speakers.copy.overview.owner.refreshed.prefix = 更新

journal.window.speakers.copy.overview.owner.samples.cap.suffix = （サンプルの上限）

journal.window.speakers.copy.overview.owner.samples.label = 声のサンプル

journal.window.speakers.copy.overview.owner.status.error = 声の状態を読み込めませんでした

journal.window.speakers.copy.overview.owner.streams.label = この声が現れる場所

journal.window.speakers.copy.overview.owner.streams.unknown = まだ特定されていません

journal.window.speakers.copy.overview.quality.error.heading = 声の品質を読み込めませんでした

journal.window.speakers.copy.overview.quality.header = 声の品質

journal.window.speakers.copy.overview.quality.high.label = 名前あり

journal.window.speakers.copy.overview.quality.medium.label = 名前の候補あり、要確認

journal.window.speakers.copy.overview.quality.prebootstrap = 自分の声はまだ学習中です

journal.window.speakers.copy.overview.quality.unlabeled.label = まだ名前がありません

journal.window.speakers.copy.overview.quality.unreadable.warning = 一部のローカルの話者ファイルを読み取れませんでした

journal.window.speakers.copy.overview.today.link.label = 今日の確認 →

journal.window.speakers.copy.overview.your.voice.confirmed = 確定済み

journal.window.speakers.copy.overview.your.voice.header = 自分の声

journal.window.speakers.copy.overview.your.voice.learning = まだ確定していません

journal.window.speakers.copy.owner.build.failed = 自分の声を保存できませんでした。しばらくしてからもう一度お試しください。

journal.window.speakers.copy.owner.candidate.effect = これが自分の声であれば、過去の会話で自分の発言が「自分」と表示されます。今日と過去7日間のアクティビティは、登場する人とまとめの文章がそれに合わせて書き換えられ、それより前のものはそのまま残ります。

journal.window.speakers.copy.owner.candidate.title = これは自分の声ですか？

journal.window.speakers.copy.owner.choose.heading = 保存した声に気になるところがありますか？

journal.window.speakers.copy.owner.confirm.label = はい、自分です

journal.window.speakers.copy.owner.confirmed.summary = 保存した自分の声を使って、過去の会話と新しい会話の自分の発言に、ジャーナルがラベルを付けます。

journal.window.speakers.copy.owner.identity.needed = どの声が自分のものかジャーナルがわかるように、設定に自分の名前を追加してください。

journal.window.speakers.copy.owner.identity.needed.label = 自分の名前を追加

journal.window.speakers.copy.owner.not.ready.needs.more = 自分の声はジャーナルが毎日探し、見つかると確認を求めます。今すぐ教えることもできます。

journal.window.speakers.copy.owner.not.ready.short.or.mixed = これまでの発言は短いものやほかの声と混ざったものが多いため、自分の声を教えるのがいちばん効果的です。

journal.window.speakers.copy.owner.redo.body = 自分が話した長めの発言に印を付けてから、「自分の声を更新」を選んでください。保存した声が変更されるのは、新しい発言が十分に近いと判定され、品質チェックに通った場合だけです。

journal.window.speakers.copy.owner.redo.done = 自分の声を更新しました

journal.window.speakers.copy.owner.redo.label = 自分の声をもう一度教える

journal.window.speakers.copy.owner.redo.not.enough = 長めの発言をもう少し教えてから、自分の声を更新してください。

journal.window.speakers.copy.owner.redo.refused = 教えた発言が保存した声と十分に一致しなかったため、ジャーナルは保存した声を残しました。ほかの人の声が保存されている場合や声が変わった場合は、まず保存した声を削除してからもう一度教えてください。

journal.window.speakers.copy.owner.redo.refused.quality = 教えた発言が品質チェックに通らなかったため、ジャーナルは保存した声を残しました。自分だけが話している長めの発言を増やして、もう一度お試しください。

journal.window.speakers.copy.owner.redo.refused.title = 保存した声は変更されていません

journal.window.speakers.copy.owner.redo.save.label = 自分の声を更新

journal.window.speakers.copy.owner.redo.title = 自分の声をもう一度教える

journal.window.speakers.copy.owner.redo.unchanged = 保存した声は教えた内容とすでに一致しているため、何も変更されていません。

journal.window.speakers.copy.owner.refine.desc = もう一度教えると精度が上がります。保存した声が変更されるのは、教えた内容が十分に近いと判定され、品質チェックに通った場合だけです。

journal.window.speakers.copy.owner.refine.title = 保存した声は自分の声で、見逃されることが多い場合

journal.window.speakers.copy.owner.reject.label = いいえ、自分ではありません

journal.window.speakers.copy.owner.relabel.done = 過去の会話に、どの発言が自分のものか表示されるようになりました。

journal.window.speakers.copy.owner.relabel.scope = 今日と過去7日間のアクティビティは、登場する人とまとめの文章がそれに合わせて書き換えられ、それより前のものはそのまま残ります。新しい会話では、これから自分の発言が「自分」と表示されます。

journal.window.speakers.copy.owner.relabel.started = 自分の声を保存しました。ジャーナルは今、すべての月の過去の会話にラベルを付け直しています。このページを閉じても構いません。

journal.window.speakers.copy.owner.relabel.waiting = 過去の会話は1日以内に更新されます。

journal.window.speakers.copy.owner.replace.desc = まず保存した声を削除してから、自分の声を教えてください。新しい声を教えるまで、自動の話者ラベルは消えます。

journal.window.speakers.copy.owner.replace.title = ほかの人の声が保存されている場合、または最初からやり直したい場合

journal.window.speakers.copy.owner.reveal.close.label = 続ける

journal.window.speakers.copy.owner.reveal.title = 自分の声を確定しました

journal.window.speakers.copy.owner.teach.body = 自分が話した長めの発言にタグを付けてください。品質チェックに通ると、自分の声は自動で保存され、すべての月の過去の会話へのラベル付け直しが始まります。

journal.window.speakers.copy.owner.teach.busy = 声の更新は処理中です。しばらくしてから次の発言でお試しください

journal.window.speakers.copy.owner.teach.empty = 過去2週間の発言には、教えるのに使えるものがまだありません

journal.window.speakers.copy.owner.teach.exhausted.title = 今は以上です

journal.window.speakers.copy.owner.teach.failed = 声の更新が完了しませんでした。しばらくしてから別の発言でお試しください

journal.window.speakers.copy.owner.teach.instead.label = 代わりに自分の声を教える

journal.window.speakers.copy.owner.teach.loading = 教えるのに使える発言を探しています…

journal.window.speakers.copy.owner.teach.mine.label = 自分です

journal.window.speakers.copy.owner.teach.not.me.label = 自分ではありません

journal.window.speakers.copy.owner.teach.not.me.response = わかりました。次へ進みます

journal.window.speakers.copy.owner.teach.partial = 最近の録音の一部を含められませんでした

journal.window.speakers.copy.owner.teach.pause.label = 一時停止

journal.window.speakers.copy.owner.teach.paused = 学習を一時停止中

journal.window.speakers.copy.owner.teach.refused.title = まだ準備ができていません

journal.window.speakers.copy.owner.teach.skip.label = 今はスキップ

journal.window.speakers.copy.owner.teach.start.label = 教え始める

journal.window.speakers.copy.owner.teach.title = 自分の声を教える

journal.window.speakers.copy.owner.undo.cancel.label = 保存した声を残す

journal.window.speakers.copy.owner.undo.confirm.body = 保存した声は削除され、この先戻ることはありません。新しい声を教えるまで、過去の会話に自動で付いた話者ラベルも、ほかの人の分を含めて消えます。

journal.window.speakers.copy.owner.undo.confirm.label = 保存した声を削除

journal.window.speakers.copy.owner.undo.confirm.safe = 録音、手動で付けたラベル、保存済みのほかの人の声はそのまま残ります。次に自分の声を教えると、声が一致する発言にはすべての月で自動でラベルが付け直されます。

journal.window.speakers.copy.owner.undo.confirm.title = 保存した声を削除しますか？

journal.window.speakers.copy.owner.undo.done = 保存した声を削除しました。今すぐ自分の声を教えると、声が一致する発言にはすべての月でジャーナルが自動でラベルを付け直します。

journal.window.speakers.copy.owner.undo.failed = 自分の声を削除できませんでした。しばらくしてからもう一度お試しください。

journal.window.speakers.copy.owner.undo.fold.item1 = ジャーナルは、削除した声をもう一度自動で候補に出すことはありません。

journal.window.speakers.copy.owner.undo.fold.item2 = 保存した声を使わず発言内容から推測した名前は、その日をやり直さない限り消えたままです。

journal.window.speakers.copy.owner.undo.fold.item3 = 今日と過去7日間のアクティビティのまとめの文章は自動で更新されます。それより前のものは、その日をやり直さない限りそのまま残ります。

journal.window.speakers.copy.owner.undo.fold.item4 = 先にエクスポートする必要はありません。この操作で録音や文字起こしが削除されることはなく、エクスポートをインポートしても元に戻るのではなくジャーナルに追加されるだけです。

journal.window.speakers.copy.owner.undo.fold.summary = 以前のまとめの文章、推測した名前、エクスポート

journal.window.speakers.copy.owner.undo.hold.note = この処理が終わると「自分の声を教える」が再び使えます。消去中もこのページを離れて構いません。

journal.window.speakers.copy.owner.undo.label = 保存した声を削除

journal.window.speakers.copy.owner.undo.running.heading = 自動の話者ラベルを消去中

journal.window.speakers.copy.play.from.here.label = ここから再生

journal.window.speakers.copy.preview.back = 戻る

journal.window.speakers.copy.preview.body.fresh = この声が現れたすべての会話に適用されます。これまでの会話も、これからの会話も含みます。

journal.window.speakers.copy.receipt.undo = 元に戻す

journal.window.speakers.copy.sample.unavailable = このサンプルは利用できません

journal.window.speakers.copy.sample.unverified.evidence = 未検証の根拠

journal.window.speakers.copy.search.error = 人を検索できませんでした。もう一度お試しください。

journal.window.speakers.copy.search.label = ほかの人

journal.window.speakers.copy.search.placeholder = 人を検索

journal.window.speakers.copy.sheet.title = 何度も現れる声

journal.window.speakers.copy.shelf.candidates = この声の周囲にいた人:

journal.window.speakers.copy.shelf.mentions = この声の近くで名前が出てきた人:

journal.window.speakers.copy.shelf.no.evidence = この声の周囲にほかの人はいませんでした。人を検索:

journal.window.speakers.copy.this.is.me = これは自分です

journal.window.speakers.copy.this.is.me.guidance = 自分の声は、ほかの人の声とは別に、このページの「自分の声」カードで教えます。

journal.window.speakers.copy.this.is.me.jump = 自分の声へ移動

journal.window.speakers.copy.tr.not.in.new.voices = この声はまだ「名前のない声」には出ていません。あと数回現れる必要があります。

journal.window.speakers.copy.undo.done = 元に戻しました。この声は「名前のない声」に戻っています。

journal.window.speakers.copy.view.voice.samples = 声のサンプルを表示

journal.window.speakers.day.discovery.more = { $count_quantity ->
       *[other] ほか{ $count }件を表示
    }

journal.window.speakers.day.discovery.pattern.count = { $count_quantity ->
       *[other] 名前を付けた誰とも一致しない、繰り返し現れる声のパターンが{ $count }件あります。サンプルをいくつか聞いて名前を付けてください。
    }

journal.window.speakers.day.discovery.unnamed.count = { $count_quantity ->
       *[other] ジャーナル全体の名前のない声（{ $count }件）
    }

journal.window.speakers.day.up = 話者ページに戻る

journal.window.speakers.disclosure.label.why.not.yet = まだの理由

journal.window.speakers.discovery.invalid.embeddings = 一部の声のサンプルは使えなかったためスキップしました。

journal.window.speakers.discovery.labels.busy = 別の更新が実行中のため、話者ラベルを更新できませんでした。

journal.window.speakers.discovery.not.ran = 名前のない声はまだ探していません。始めるには上の「名前のない声を探す」を使ってください。

journal.window.speakers.discovery.owner.identity.invalid = 設定された所有者のアイデンティティに確認が必要なため、名前のない声の検索を開始できませんでした。

journal.window.speakers.discovery.owner.voice.unavailable = 名前のない声の検索を始める前に、自分の声をセットアップする必要があります。

journal.window.speakers.discovery.sample.count = { $count_quantity ->
       *[other] サンプル{ $count }件
    }

journal.window.speakers.discovery.segment.count = { $count_quantity ->
       *[other] 区間{ $count }個
    }

journal.window.speakers.discovery.unlabeled.count = { $count_quantity ->
       *[other] 声{ $count }件
    }

journal.window.speakers.discovery.unused.samples = { $samples_quantity ->
       *[other] 使えなかった声のサンプルがあります（{ $samples }件）
    }

journal.window.speakers.discovery.voice.changed = このページを読み込んでからその声が変更されました。ページを再読み込みしてみてください。

journal.window.speakers.discovery.voice.not.found = その声が見つかりませんでした。ページを再読み込みしてみてください。

journal.window.speakers.discovery.voice.owner.unavailable = 自分の声にほかの人の名前が付かないよう、先に自分の声をセットアップする必要があります。

journal.window.speakers.discovery.voice.principal = 自分の声はここではなく、別の場所でセットアップします。

journal.window.speakers.discovery.voiceprint.busy = 別の更新が実行中のため、その声を更新できませんでした。

journal.window.speakers.error.attribution.owner.identity.invalid = 設定された所有者のアイデンティティに確認が必要なため、その話者の割り当てを変更できませんでした。

journal.window.speakers.error.change.conflict = その話者の変更は今実行できません。

journal.window.speakers.error.change.not.found = その話者の変更が見つかりませんでした。

journal.window.speakers.error.change.one.way = 声に名前を付けた操作は元に戻せません。

journal.window.speakers.error.change.recoverable = その話者の変更は完了しませんでした。しばらくしてからもう一度お試しください。

journal.window.speakers.error.change.repair.required = その話者の変更は途中で止まっており、まだ完了できません。

journal.window.speakers.error.configured.owner.identity.is.not.admitted = 設定された所有者のアイデンティティは受け入れられていません

journal.window.speakers.error.embedding.too.similar.to.owner.voice.cannot.save = 埋め込みベクトルが自分の声と似すぎているため保存できません

journal.window.speakers.error.files.busy = 話者ファイルは処理中です。しばらくしてからもう一度お試しください。

journal.window.speakers.error.invalid.day.format = 日付の形式が無効です

journal.window.speakers.error.invalid.limit.offset.parameter = limit/offsetパラメーターが無効です

journal.window.speakers.error.invalid.month.format.expected.yyyymm = 月の形式が無効です。YYYYMMを指定してください

journal.window.speakers.error.invalid.sort.parameter = 並べ替えパラメーターが無効です

journal.window.speakers.error.invalid.speaker.parameter = 話者パラメーターが無効です

journal.window.speakers.error.naming.needs.request.id = この操作には、実行元のコンピューターのsolstoneが新しいバージョンである必要があります。そのコンピューターでsolstoneをアップデートするか、--request-idにまだ使ったことのない値を指定して、コマンドをもう一度実行してください。

journal.window.speakers.error.no.transcript.found = 文字起こしが見つかりませんでした

journal.window.speakers.error.one.of.those.values.couldn.t.be.used = その値の1つは使えませんでした。

journal.window.speakers.error.owner.confirm.identity.invalid = 設定された所有者のアイデンティティに確認が必要なため、自分の声を確定できませんでした。

journal.window.speakers.error.owner.confirm.review.required = ブラウザの話者ページでこの候補を確定してください。

journal.window.speakers.error.speaker.quality.couldn.t.be.loaded.because.your.configured.owner.identity = 設定された所有者のアイデンティティに確認が必要なため、声の品質を読み込めませんでした。

journal.window.speakers.error.status.owner.identity.invalid = 設定された所有者のアイデンティティに確認が必要なため、話者の状態を読み込めませんでした。

journal.window.speakers.error.task.conflict = その話者タスクはすでに別のオプションで実行中です。

journal.window.speakers.error.task.not.found = その話者タスクが見つかりませんでした。

journal.window.speakers.error.that.day.couldn.t.be.used = その日は使えませんでした。

journal.window.speakers.error.that.month.couldn.t.be.used = その月は使えませんでした。

journal.window.speakers.error.that.request.couldn.t.be.used = そのリクエストは使えませんでした。

journal.window.speakers.error.that.request.didn.t.finish = そのリクエストは完了しませんでした。

journal.window.speakers.error.that.speaker.command.didn.t.finish = その話者コマンドは完了しませんでした。

journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded = その話者の確認画面を読み込めませんでした。

journal.window.speakers.error.voice.required = 声をもう一度開いてください。ターミナルでは、`solstone call speakers presence CLUSTER_ID`を実行してから、`--lines-digest CODE`を付けて、声の名前付けまたは却下をもう一度実行してください。

journal.window.speakers.error.voice.sentence.id.must.be.an.integer = voice_sentence_idは整数にしてください

journal.window.speakers.error.voice.update = この声に名前を付けるには、solstoneをアップデートしてください。

journal.window.speakers.error.wipe.busy = ジャーナルは今、録音を処理中です。しばらくしてからもう一度お試しください。

journal.window.speakers.error.wipe.held = 現在、声を消去できないため、何も消去されていません。

journal.window.speakers.error.your.owner.voice.couldn.t.be.loaded.because.your.configured.owner.identity = 設定された所有者のアイデンティティに確認が必要なため、自分の声を読み込めませんでした。

journal.window.speakers.field.placeholder.find.a.voice.by.name = 名前で声を検索

journal.window.speakers.filter.clear = すべての話者を表示

journal.window.speakers.grid.all.named.count = { $quantity ->
       *[other] 区間{ $count }個（確認対象なし）
    }

journal.window.speakers.grid.to.name.count = { $quantity ->
       *[other] 確認が必要な区間{ $count }個
    }

journal.window.speakers.heading.couldn.t.load.review = 確認画面を読み込めませんでした

journal.window.speakers.heading.couldn.t.load.segments = 区間を読み込めませんでした

journal.window.speakers.heading.couldn.t.load.speakers = 話者を読み込めませんでした

journal.window.speakers.heading.named.here = ここで名前が付いている人

journal.window.speakers.heading.no.audio.sources = 音声ソースはありません

journal.window.speakers.heading.no.sentences.to.review = 確認する文はありません

journal.window.speakers.known.all.samples = { $samples_quantity ->
       *[other] サンプル全{ $samples }件
    }

journal.window.speakers.known.close.player = プレーヤーを閉じる

journal.window.speakers.known.count.sample.one = サンプル:{ $slot1 }{ $count }件

journal.window.speakers.known.count.sample.other = サンプル:{ $slot1 }{ $count }件

journal.window.speakers.known.count.segment.one = 区間:{ $slot1 }{ $count }個

journal.window.speakers.known.count.segment.other = 区間:{ $slot1 }{ $count }個

journal.window.speakers.known.fix.lines = 誰の発言かを修正

journal.window.speakers.known.inactive = 声の照合には使っていません

journal.window.speakers.known.listen = 聞く

journal.window.speakers.known.not.them.remove = { $name }ではないため外す

journal.window.speakers.known.not.them.remove.unnamed = この人ではないため外す

journal.window.speakers.known.open.recording = 録音を開く

journal.window.speakers.known.placeholder.count = { $count_quantity ->
       *[other] 仮の名前のままの声（{ $count }件）
    }

journal.window.speakers.known.sample.counter = サンプル{ $current }/{ $total }

journal.window.speakers.known.sample.counter.capped = サンプル{ $current }/{ $shown }（{ $total }件保存済み）

journal.window.speakers.known.sample.next = 次へ

journal.window.speakers.known.sample.prev = 前へ

journal.window.speakers.known.samples.empty = 保存された声のサンプルが見つかりませんでした。

journal.window.speakers.known.samples.error = 声のサンプルを読み込めませんでした。

journal.window.speakers.known.samples.loading = 声のサンプルを読み込んでいます…

journal.window.speakers.known.search.empty = 知っている声の中に「{ $query }」に一致するものはありません

journal.window.speakers.known.show.all.count = { $count_quantity ->
       *[other] すべての声を表示（{ $count }件）
    }

journal.window.speakers.line.confirm.refresh = 話者を確認しました。ジャーナルが要約を更新します。

journal.window.speakers.line.correct.refresh = 行を修正しました。ジャーナルが要約を更新します。

journal.window.speakers.line.picked = { $name }（未保存）

journal.window.speakers.line.search.hint = 名前を入力してほかの人を探す

journal.window.speakers.line.search.more = { $count_quantity ->
       *[other] ほか{ $count }人が一致しました。絞り込むには入力を続けてください。
    }

journal.window.speakers.media.error.file.not.found = そのファイルは利用できません。

journal.window.speakers.media.error.invalid.path = そのパスは使えませんでした。

journal.window.speakers.named.line.count = { $count_quantity ->
       *[other] { $count }行
    }

journal.window.speakers.notice.couldn.t.load.voice.samples = 声のサンプルを読み込めませんでした。

journal.window.speakers.option.label.assign = 割り当て…

journal.window.speakers.option.label.correct = 修正…

journal.window.speakers.owner.cooldown.until.day = その声はもう候補に出ません。自分の声は、{ $retry_day }を過ぎるとジャーナルがもう一度探します。今すぐ教えることもできます。

journal.window.speakers.owner.line.labels.error.entity.store.unreadable = ジャーナルのエンティティを読み取れません: { $detail }

journal.window.speakers.owner.line.labels.error.file.unreadable = この区間の、所有者による行ラベルを読み取れません: { $detail }

journal.window.speakers.owner.line.labels.error.line.id.mismatch = { $audio_source }の行{ $sentence_id }は、行番号ではなく文ID{ $stored }で保存されています

journal.window.speakers.owner.line.labels.error.line.not.found = 行{ $sentence_id }は{ $audio_source }の行ではありません

journal.window.speakers.owner.line.labels.error.lock = 所有者の行ラベルは処理中です: { $detail }

journal.window.speakers.owner.line.labels.error.merge.recovery.pending = 中断されたエンティティの統合が復旧待ちです

journal.window.speakers.owner.line.labels.error.no.lines = 行が指定されていません

journal.window.speakers.owner.line.labels.error.not.a.person = { $id }は人ではありません

journal.window.speakers.owner.line.labels.error.owner.not.admitted = ジャーナルの所有者のアイデンティティが確定していません

journal.window.speakers.owner.line.labels.error.person.hidden = 人{ $id }は非表示です

journal.window.speakers.owner.line.labels.error.person.merged = { $id }は{ $successor }に統合済みです

journal.window.speakers.owner.line.labels.error.person.not.found = 人{ $id }が見つかりませんでした

journal.window.speakers.owner.line.labels.error.segment.unavailable = この区間には所有者の行ラベルを付けられません: { $detail }

journal.window.speakers.owner.line.labels.error.source.unsupported = 区間の文字起こし表示間で音声ソースが一致していません（ラベル: { $labelled }、文字起こしページ: { $transcript_page }）

journal.window.speakers.owner.line.labels.error.write = 所有者の行ラベルを書き込めませんでした: { $detail }

journal.window.speakers.owner.line.labels.error.wrong.source = { $requested }の行にはラベルを付けられません。この区間のラベル対象ソースは{ $labelled }です

journal.window.speakers.owner.recordings.audio.count = { $recordings_quantity ->
       *[other] 音声付きの録音はこれまでに{ $recordings }件
    }

journal.window.speakers.owner.redo.progress.note = { $required_quantity ->
       *[other] 長めの発言を{ $required }件選んだら、「自分の声を更新」を選んでください。保存した声が変更されるのは、新しい発言が十分に近いと判定され、品質チェックに通った場合だけです。
    }

journal.window.speakers.owner.relabel.incomplete = { $count_quantity ->
       *[other] 過去の会話は更新されましたが、{ $count }件の録音を更新できませんでした。
    }

journal.window.speakers.owner.relabel.progress = { $completed_quantity ->
       *[other] 過去の会話を更新しています: { $total_quantity ->
       *[other] { $total }件の録音
    }中{ $completed }件
    }

journal.window.speakers.owner.relabel.undo.progress = { $completed_quantity ->
       *[other] 自動の話者ラベルを消去しています: { $total_quantity ->
       *[other] { $total }件の録音
    }中{ $completed }件を更新
    }

journal.window.speakers.owner.reveal.evidence.standard = 標準の根拠

journal.window.speakers.owner.reveal.evidence.strong = 強い根拠

journal.window.speakers.owner.reveal.stream.count = { $streams_quantity ->
       *[other] { $streams }か所に現れます
    }

journal.window.speakers.owner.status.error = 所有者の状態を読み込めませんでした: { $detail }

journal.window.speakers.owner.teach.progress.note = { $required_quantity ->
       *[other] 自分が話した長めの発言を{ $required }件タグ付けしてください。品質チェックに通ると、自分の声は自動で保存され、すべての月の過去の会話へのラベル付け直しが始まります。
    }

journal.window.speakers.owner.teaching.exhausted.progress = { $statements_quantity ->
       *[other] 長めの発言{ $required_quantity ->
       *[other] { $required }件
    }中{ $statements }件を学習済み
    }

journal.window.speakers.owner.teaching.progress = { $statements_quantity ->
       *[other] 長めの発言{ $required_quantity ->
       *[other] { $required }件
    }中{ $statements }件
    }

journal.window.speakers.owner.teaching.statements = { $statements_quantity ->
       *[other] 発言{ $statements }件を学習済み
    }

journal.window.speakers.owner.voice.sample.count = { $statements_quantity ->
       *[other] この声はジャーナル内の{ $statements }件の発言に含まれています。判断する前にサンプルを再生して聞いてみてください。
    }

journal.window.speakers.owner.write.owner.voice.error.detail.audio.sha256.must.be.a.non = audio_sha256は空でない16進数ハッシュにしてください

journal.window.speakers.owner.write.owner.voice.error.detail.awareness.state.is.not.candidate = 状況の把握の状態が候補ではありません

journal.window.speakers.owner.write.owner.voice.error.detail.candidate.version.mismatch.or.stale.generation = 候補のバージョンが一致しないか、世代が古くなっています

journal.window.speakers.owner.write.owner.voice.error.detail.configured.owner.identity.is.not.admitted = 設定された所有者のアイデンティティは受け入れられていません

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.day.format = 日付の形式が無効です

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.segment.key = 区間キーが無効です

journal.window.speakers.owner.write.owner.voice.error.detail.missing.required.fields = 必須の入力欄が未入力です

journal.window.speakers.owner.write.owner.voice.error.detail.no.candidate.available = 利用できる候補がありません

journal.window.speakers.owner.write.owner.voice.error.detail.no.data.provided = データがありません

journal.window.speakers.owner.write.owner.voice.error.detail.no.owner.voice.is.saved = 自分の声は保存されていません

journal.window.speakers.owner.write.owner.voice.error.detail.owner.build.failed = 自分の声を作成できませんでした

journal.window.speakers.owner.write.owner.voice.error.detail.request.body.must.be.a.json = リクエスト本文はJSONオブジェクトにしてください

journal.window.speakers.owner.write.owner.voice.error.detail.sample.hash.verification.failed = サンプルのハッシュ検証に通りませんでした

journal.window.speakers.owner.write.owner.voice.error.detail.sample.not.found.in.active.candidate = 現在の候補サンプル内にサンプルが見つかりません

journal.window.speakers.owner.write.owner.voice.error.detail.use.one.file.name.without.a = パスを含めず、ファイル名だけを指定してください

journal.window.speakers.owner.write.owner.voice.guidance.owner.centroid.already.exists.run.solstone = 自分の声のセントロイドはすでにあります。現在の手動タグから更新するには{ $slot1 }を実行してください。

journal.window.speakers.owner.write.owner.voice.response.a.required.field.is.missing = 必須の入力欄が未入力です。

journal.window.speakers.owner.write.owner.voice.response.source.name.is.invalid = ソース名が無効です。

journal.window.speakers.owner.write.owner.voice.response.that.day.couldn.t.be.used = その日は使えませんでした。

journal.window.speakers.owner.write.owner.voice.response.that.json.request.couldn.t.be = そのJSONリクエストを読み取れませんでした。

journal.window.speakers.owner.write.owner.voice.response.that.person.couldn.t.be.found = その人が見つかりませんでした。

journal.window.speakers.owner.write.owner.voice.response.that.request.had.no.data.in = そのリクエストにはデータがありませんでした。

journal.window.speakers.owner.write.owner.voice.response.that.segment.or.stream.couldn.t = その区間またはストリームは使えませんでした。

journal.window.speakers.owner.write.owner.voice.response.that.speaker.candidate.is.no.longer = その話者の提案は古くなっています。

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.couldn.t.run = 設定された所有者のアイデンティティに確認が必要なため、その話者コマンドを実行できませんでした。

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.didn.t.finish = その話者コマンドは完了しませんでした。

journal.window.speakers.owner.write.owner.voice.response.that.speaker.review.couldn.t.be = その話者の確認画面を読み込めませんでした。

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.could.not.be = その話者サンプルはディスク上の根拠と照合して検証できませんでした。

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.does.not.have = その話者サンプルには有効な根拠ハッシュがありません。

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.has.unverified.audio = その話者サンプルには未検証の音声の根拠があります。

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.is.not.part = その話者サンプルは現在の候補に含まれていません。

journal.window.speakers.owner.write.owner.voice.response.that.voice.couldn.t.be.updated = 現在、その声は処理中のため更新できません。少し待ってからもう一度お試しください。

journal.window.speakers.owner.write.owner.voice.response.there.s.no.saved.voice.to = 元に戻せる保存済みの声はありません。

journal.window.speakers.quality.details = 詳細

journal.window.speakers.quality.progress.statements = { $count_quantity ->
       *[other] 長めの発言{ $count }件
    }

journal.window.speakers.quality.segments.aside = { $count_quantity ->
       *[other] { $count }個の区間は今のところ別に取り分けられています。
    }

journal.window.speakers.quality.segments.unchecked = { $count_quantity ->
       *[other] { $count }個の区間は、まだ名前の確認が行われていません。
    }

journal.window.speakers.quality.sentence.named = { $named_quantity ->
       *[other] 過去{ $days_quantity ->
       *[other] { $days }日間
    }で、{ $total_quantity ->
       *[other] { $total }行
    }中{ $named }行に名前が付いています。確認が必要な名前の候補はありません。
    }

journal.window.speakers.quality.sentence.none = { $days_quantity ->
       *[other] 過去{ $days }日間で、名前を付ける行はありませんでした。
    }

journal.window.speakers.quality.sentence.review = { $named_quantity ->
       *[other] 過去{ $days_quantity ->
       *[other] { $days }日間
    }で、{ $total_quantity ->
       *[other] { $total }行
    }中{ $named }行に名前が付いており、{ $review_quantity ->
       *[other] { $review }行
    }の確認が必要です。
    }

journal.window.speakers.sample.ordinal = サンプル{ $sample_number }

journal.window.speakers.section.heading.ready.to.review = 確認できます

journal.window.speakers.segment.lines.named = { $total_quantity ->
       *[other] { $total }行中{ $named }行に名前あり
    }

journal.window.speakers.segment.meeting.matching.prompt = { $count_quantity ->
       *[other] この会議には名前付きの話者が{ $count }人いますが、まだ声の照合ができません。数文でも割り当てると、今後の会議での声の照合精度が上がります。
    }

journal.window.speakers.segment.review.badge = { $quantity ->
       *[other] 要確認{ $count }件
    }

journal.window.speakers.segment.speaker.count = { $count_quantity ->
       *[other] 話者{ $count }人
    }

journal.window.speakers.segment.speakers = { $speakers_quantity ->
       *[other] { $start_time }～{ $end_time }、話者{ $speakers }人
    }

journal.window.speakers.segment.speakers.and.review = { $speakers_quantity ->
       *[other] { $start_time }～{ $end_time }、話者{ $speakers }人、{ $review_quantity ->
       *[other] 要確認{ $needs_review }件
    }
    }

journal.window.speakers.segment.times = { $start_time }～{ $end_time }

journal.window.speakers.segment.visible.total = { $visible_quantity ->
       *[other] { $total_quantity ->
       *[other] { $total }件
    }中{ $visible }件
    }

journal.window.speakers.segments.show.more = { $shown_quantity ->
       *[other] さらに区間を読み込む（{ $total_quantity ->
       *[other] { $total }件
    }中{ $shown }件）
    }

journal.window.speakers.sentences.visible.range = { $shown_quantity ->
       *[other] 文（{ $total_quantity ->
       *[other] { $total }件
    }中{ $shown }件）
    }

journal.window.speakers.status.text.no.name.yet = まだ名前がありません

journal.window.speakers.status.text.no.transcript = （文字起こしなし）

journal.window.speakers.status.text.not.yet.named = 名前のない声

journal.window.speakers.status.text.play.from.here = ここから再生

journal.window.speakers.status.text.set.aside = 別に取り分ける

journal.window.speakers.status.text.this.sample.isn.t.available = このサンプルは利用できません

journal.window.speakers.status.text.try.again = 再試行

journal.window.speakers.status.text.unverified.evidence = 未検証の根拠

journal.window.speakers.text.loading.known.voices = 知っている声を読み込んでいます…

journal.window.speakers.text.loading.voice.quality = 声の品質を読み込んでいます…

journal.window.speakers.text.loading.your.voice = 自分の声を読み込んでいます…

journal.window.speakers.tooltip.back.s = 5秒戻る

journal.window.speakers.tooltip.playback.speed = 再生速度

journal.window.speakers.visible.text.couldn.t.load.audio.the.file = 音声を読み込めませんでした。ファイルがないか、対応していない形式の可能性があります

journal.window.speakers.visible.text.couldn.t.load.this.audio = この音声を読み込めませんでした

journal.window.speakers.visible.text.loading = 読み込んでいます…

journal.window.speakers.visible.text.loading.new.voices = 名前のない声を読み込んでいます…

journal.window.speakers.visible.text.needs.review = 要確認

journal.window.speakers.visible.text.no.audio.file.available = 利用できる音声ファイルがありません

journal.window.speakers.visible.text.no.sentences.match.this.filter = このフィルターに一致する文はありません

journal.window.speakers.visible.text.not.yet.identified = まだ特定されていません

journal.window.speakers.visible.text.owner.voiceprint = 自分の声紋

journal.window.speakers.visible.text.select.a.segment.from.the.list = リストから区間を選択して、話者の割り当てを確認してください

journal.window.speakers.visible.text.speakers.haven.t.been.identified.yet = 話者はまだ特定されていません。声の照合精度を上げるには、いくつかの文に話者を割り当ててください。

journal.window.speakers.visible.text.unassigned = 未割り当て

journal.window.speakers.visible.text.unknown.speaker = 名前のない声

journal.window.speakers.voice.analysis.error = 声のパターンを分析できませんでした: { $detail }

journal.window.speakers.who.conversations = { $count_quantity ->
       *[other] この声は{ $count }件の会話に出てきました。名前を付けると、ジャーナルがこの声を再び認識しやすくなります。
    }

journal.window.speakers.who.create.named.person = 「{ $person_name }」を新しい人として追加

journal.window.speakers.who.evidence.meeting.notes = { $count_quantity ->
       *[other] そのうち{ $count }日分の会議メモ内
    }

journal.window.speakers.who.evidence.on.screen = { $count_quantity ->
       *[other] これらの会話のうち{ $count }件の画面に表示
    }

journal.window.speakers.who.identify.confirm.first.name = はい、{ $first_name }です

journal.window.speakers.who.identify.preview.existing.voice = { $person_name }の声はすでにジャーナルにあります。この声は、もう一つの声のサンプルとして残ります。

journal.window.speakers.who.identify.preview.heading = この声は{ $person_name }の声になります

journal.window.speakers.who.identify.receipt.conversations = この声が含まれる会話はすべて、{ $person_name }と表示されるようになりました。

journal.window.speakers.who.identify.receipt.heading = { $person_name }の声がジャーナルに入りました

journal.window.speakers.who.keep.separate.decline = いいえ、{ $person_name }です

journal.window.speakers.who.keep.separate.heading = { $person_name }とは別の人ですか？

journal.window.speakers.who.keep.separate.reason = { $person_name }はすでにジャーナルにいます。別の人であれば、別々のままにして混ぜることはありません。

journal.window.speakers.who.preview.fact.count = { $statements_quantity ->
       *[other] すべてジャーナル内にある{ $conversations_quantity ->
       *[other] { $conversations }件の会話
    }で{ $statements }件の発言。これは元に戻せます。
    }

journal.window.speakers.who.search.no.person = ジャーナル内に「{ $query }」と一致する人はいません

journal.window.speakers.who.undo.partial.count = { $restored_quantity ->
       *[other] 元に戻す処理はこの声の一部のみ復元しました。{ $restored }件が元に戻り、{ $skipped_quantity ->
       *[other] { $skipped }件
    }はそのまま残っています。もう一度お試しください。
    }

journal.window.speakers.who.voice.changed = この声を開いてから声の一覧が変わりました。この声が「名前のない声」にあるか確認してください。

journal.window.speakers.window.explanation.couldn.t.load.known.voices = 知っている声を読み込めませんでした

journal.window.speakers.window.explanation.couldn.t.load.more.segments = さらに区間を読み込めませんでした

journal.window.speakers.window.explanation.couldn.t.load.new.voices.right = 現在、名前のない声を読み込めません。

journal.window.speakers.window.explanation.couldn.t.refresh.review.showing.last = 確認画面を更新できませんでした。最後に確認できた状態を表示しています。

journal.window.speakers.window.explanation.couldn.t.reload.segments.showing.the = 区間を再読み込みできませんでした。最後に読み込んだ区間を表示しています。

journal.window.speakers.window.explanation.look.for.new.voices = 名前のない声を探す

journal.window.speakers.window.explanation.looking.for.new.voices.waits.until = 今確認している声の操作が終わるまで、名前のない声の検索は待機します。

journal.window.speakers.window.explanation.no.new.voices.are.waiting = 待機中の名前のない声はありません。

journal.window.speakers.window.explanation.no.new.voices.are.waiting.check = 待機中の名前のない声はありません。いつでももう一度確認できます。

journal.window.speakers.window.explanation.no.speaker.segments.found.for.this = この日の話者の区間はまだ見つかっていません

journal.window.speakers.window.explanation.no.speakers.discovered.today = この日は話者が見つかりませんでした

journal.window.speakers.window.explanation.nothing.has.looked.for.new.voices = 名前のない声はまだ探していません。

journal.window.speakers.window.explanation.something.went.wrong.try.again = 問題が発生しました。もう一度お試しください

journal.window.speakers.window.explanation.that.speaker.review.couldn.t.be = その話者の確認画面を読み込めませんでした。

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any = この区間には音声がありません

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any.variant2 = この区間にはまだ扱える文がありません

journal.window.speakers.window.state.text.attribution.confirmed = 話者を確認済み

journal.window.speakers.window.state.text.context.match = 前後の内容の一致

journal.window.speakers.window.state.text.just.now = たった今

journal.window.speakers.window.state.text.looking.for.new.voices = 名前のない声を探しています…

journal.window.speakers.window.state.text.only.speaker = 話者1人のみ

journal.window.speakers.window.state.text.setting.match = 場面の一致

journal.window.speakers.window.state.text.voice.match = 声の一致

journal.window.speakers.window.state.text.voice.profile.match = 声のプロフィールの一致

journal.window.speakers.window.state.text.you.assigned = 自分で割り当て

journal.window.speakers.window.state.text.you.confirmed = 自分で確認

journal.window.speakers.window.state.text.you.corrected = 自分で修正

journal.window.speakers.window.state.text.you.identified = 自分で特定

journal.window.speakers.wipe.error.not.utf8 = ジャーナル内の名前を読み取れません: { $path }

journal.window.speakers.wipe.error.path = 成果物のパスを取得できませんでした: { $error }

journal.window.speakers.wipe.error.read = { $path }の成果物ディレクトリの読み取りに失敗しました: { $source }

journal.window.stats.accessible.name.day.token.activity.rollup = 過去30日間のトークンアクティビティの集計

journal.window.stats.accessible.name.generate.and.cogitate.comparison = 思考アクティビティの内訳

journal.window.stats.accessible.name.model.token.activity.table = モデル別のトークンアクティビティ表

journal.window.stats.accessible.name.provider.token.activity.table = プロバイダー別のトークンアクティビティ表

journal.window.stats.accessible.name.selected.token.day = 選択した日のトークン

journal.window.stats.activities.accessible = アクティビティがある直近30日分の種類別アクティビティ件数

journal.window.stats.activities.empty = アクティビティデータはまだありません

journal.window.stats.backlog.action.contrast = 「今すぐ処理」は未処理の作業を仕上げ、「まとめの文章を作り直す」はその日の要約を書き直します。

journal.window.stats.backlog.automatic = 最新の日の分から自動で処理が続きます。

journal.window.stats.backlog.catching.up = 遅れを取り戻しています

journal.window.stats.backlog.caught.up = ジャーナルはすべて最新です。

journal.window.stats.backlog.details = 処理の詳細

journal.window.stats.backlog.older.audio.count = { $quantity ->
       *[other] 過去30日間より前の古い音声区間が{ $count }個、まだ文字起こし待ちです。
    }

journal.window.stats.backlog.older.waiting.count = { $quantity ->
       *[other] 過去30日間より前の項目が{ $count }件、まだまとめの文章の作成待ちです。
    }

journal.window.stats.backlog.process.now = 今すぐ処理

journal.window.stats.backlog.queued = 順番待ちです。今処理しています

journal.window.stats.backlog.reason.context.window = 要約が長すぎて、モデルが一度に読めませんでした

journal.window.stats.backlog.reason.retry = 完了できませんでした。再試行します

journal.window.stats.backlog.reason.sensed = 受け取り済みですが、まだ思考が終わっていません

journal.window.stats.backlog.reason.unattempted = まだ確認していません

journal.window.stats.backlog.redo.cancel = そのままにする

journal.window.stats.backlog.redo.confirm = この日のまとめの文章を作り直しますか？ 録音、画面収録、文字起こし、話者ラベル、保存済みの編集はそのまま残ります。選んだモデルを使って、この日のアクティビティ、体験、ほかの要約、1日のまとめを書き直します。

journal.window.stats.backlog.redo.confirm.day = { $day }のまとめの文章を作り直しますか？ 録音、画面収録、文字起こし、話者ラベル、保存済みの編集はそのまま残ります。選んだモデルを使って、この日のアクティビティ、体験、ほかの要約、1日のまとめを書き直します。

journal.window.stats.backlog.redo.confirm.day.own.key = { $day }のまとめの文章を作り直しますか？ 録音、画面収録、文字起こし、話者ラベル、保存済みの編集はそのまま残ります。選んだモデルを使って、この日のアクティビティ、体験、ほかの要約、1日のまとめを書き直すため、プロバイダーから追加料金が発生する可能性があります。

journal.window.stats.backlog.remaining.count = { $quantity ->
       *[other] 残り{ $count }手順
    }

journal.window.stats.backlog.repair.fallback = 処理のステップが失敗し続けています。もう一度お試しください

journal.window.stats.backlog.scope = 過去30日間

journal.window.stats.backlog.stuck.badge = 止まっています

journal.window.stats.backlog.stuck.description = 自動では処理を完了できなかった日です。各日に現在の状態が表示されます。

journal.window.stats.backlog.stuck.heading = 手助けが必要な日

journal.window.stats.backlog.unfinished.multiple.days = { $quantity ->
       *[other] { $count }件のアクティビティの処理が完了できませんでした。最も古い日: { $oldest_day } →
    }

journal.window.stats.backlog.unfinished.one.day = { $quantity ->
       *[other] { $oldest_day }のアクティビティ（{ $count }件）の処理が完了できませんでした →
    }

journal.window.stats.backlog.unknown = 今、ジャーナルが最新かどうか確認できません。

journal.window.stats.backlog.waiting.count = { $quantity ->
       *[other] ジャーナル内の{ $count }件の項目が、まだまとめの文章の作成待ちです。
    }

journal.window.stats.backlog.work.remaining = 残りの作業

journal.window.stats.button.label.cached = キャッシュ済み

journal.window.stats.button.label.model = モデル

journal.window.stats.button.label.provider = プロバイダー

journal.window.stats.button.label.requests = リクエスト

journal.window.stats.button.label.token.share = トークン割合

journal.window.stats.button.label.tokens = トークン

journal.window.stats.chart.categories.caption = { $day }: { $total }（{ $categories }）

journal.window.stats.chart.category.value = { $name }: { $count }

journal.window.stats.chart.date = { $month }{ $day }日

journal.window.stats.chart.empty = データがありません

journal.window.stats.chart.hours.accessible = 1日あたりの音声と画面の時間を示す棒グラフ

journal.window.stats.chart.hours.audio = 音声

journal.window.stats.chart.hours.caption = { $day }: { $total }時間（音声: { $audio }時間、画面: { $screen }時間）

journal.window.stats.chart.hours.caption.disk = { $day }: { $total }時間（音声: { $audio }時間、画面: { $screen }時間）、ディスク: { $storage }

journal.window.stats.chart.hours.empty.detail = 音声や画面のアクティビティはまだありません

journal.window.stats.chart.hours.empty.heading = アクティビティはまだありません

journal.window.stats.chart.hours.screen = 画面

journal.window.stats.chart.hours.tip = { $day }（音声: { $audio }時間、画面: { $screen }時間）

journal.window.stats.chart.hours.tip.disk = { $day }（音声: { $audio }時間、画面: { $screen }時間、ディスク: { $storage }）

journal.window.stats.chart.hours.value = { $hours }時間

journal.window.stats.chart.inspection.caption = 日:{ $slot1 }

journal.window.stats.chart.inspection.empty = { $day }: 0

journal.window.stats.chart.inspection.label = 日

journal.window.stats.chart.other = その他

journal.window.stats.day.state.unknown = 状態を確認できません

journal.window.stats.empty.processing.link = { $heading_start }統計はまだありません。{ $heading_end }{ $health_start }システムの状態{ $health_end }で処理状況を確認してください。

journal.window.stats.empty.processing.status.link = { $heading_start }統計はまだありません。{ $heading_end }{ $health_start }状態{ $health_end }で処理を確認してください。

journal.window.stats.facets.accessible = アクティビティがある直近30日分の分野別アクティビティ件数

journal.window.stats.facets.empty = 分野のデータはまだありません

journal.window.stats.facets.unassigned = 未割り当て

journal.window.stats.heatmap.accessible = 曜日と時間帯ごとのアクティビティを示すヒートマップ

journal.window.stats.heatmap.cell = { $day }{ $slot1 }{ $hour }{ $slot2 }·{ $slot3 }{ $activity }

journal.window.stats.heatmap.cell.inactive = { $day } { $hour } · アクティビティなし

journal.window.stats.heatmap.hour.am = 午前{ $slot1 }{ $hour }時

journal.window.stats.heatmap.hour.pm = 午後{ $slot1 }{ $hour }時

journal.window.stats.heatmap.midnight = 午前0時

journal.window.stats.heatmap.narrow.empty = グラフに表示できるアクティビティはまだありません。

journal.window.stats.heatmap.narrow.peak.both = いちばん活動が多いのは、平日が{ $weekday_hour }ごろ、週末が{ $weekend_hour }ごろです。1時間ごとのグリッドを表示するには、より広い画面が必要です。

journal.window.stats.heatmap.narrow.peak.weekday = 平日にいちばん活動が多いのは{ $weekday_hour }ごろです。1時間ごとのグリッドを表示するには、より広い画面が必要です。

journal.window.stats.heatmap.narrow.peak.weekend = 週末にいちばん活動が多いのは{ $weekend_hour }ごろです。1時間ごとのグリッドを表示するには、より広い画面が必要です。

journal.window.stats.heatmap.noon = 正午

journal.window.stats.heatmap.six.am = 午前6時

journal.window.stats.heatmap.six.pm = 午後6時

journal.window.stats.page.heading.stats = 統計

journal.window.stats.pending.stats = 統計の準備がまだできていません。しばらくしてからもう一度確認してください。

journal.window.stats.progress.audio = 音声処理

journal.window.stats.progress.count.pending = { $quantity ->
       *[other] 未処理{ $count }件
    }

journal.window.stats.progress.count.processed = { $quantity ->
       *[other] 処理済み{ $count }件
    }

journal.window.stats.read.failure.retry = 統計を読み込めませんでした。もう一度試してこの表示を更新してください。{ $retry_start }再試行{ $retry_end }

journal.window.stats.refresh = 更新

journal.window.stats.refresh.checked = たった今確認済み

journal.window.stats.reprocess.saved = 依頼を保存しました。

journal.window.stats.reprocess.unconfirmed = その依頼を確認できませんでした。もう一度お試しください。

journal.window.stats.response.invalid.day.detail = 日付の形式が無効です

journal.window.stats.response.invalid.day.error = その日は使えませんでした。

journal.window.stats.response.invalid.month.detail = 月の形式が無効です。{ $slot1 }を指定してください

journal.window.stats.response.invalid.month.error = その月は使えませんでした。

journal.window.stats.response.read.failed.error = そのファイルは読み取れませんでした。

journal.window.stats.response.read.stats.detail = 統計データの読み取りに失敗しました

journal.window.stats.response.read.token.detail = トークンデータの読み取りに失敗しました

journal.window.stats.schema.regeneration.admin = これらの統計は古い形式で作成されました。ジャーナルが動作しているmacでjournalアプリのjournalメニューから管理者のターミナルを開き、{ $command }を実行して再作成してください。

journal.window.stats.schema.regeneration.terminal = これらの統計は古い形式で作成されました。{ $command }を実行して再作成してください。

journal.window.stats.section.heading.activities = アクティビティ

journal.window.stats.section.heading.activity.heatmap.since.your.journal.began = アクティビティのヒートマップ（ジャーナルが始まってから）

journal.window.stats.section.heading.audio.and.screen.hours.in.your = 1日あたりの音声と画面の時間（重なる時間は両方に加算）

journal.window.stats.section.heading.facets = 分野

journal.window.stats.section.heading.selected.day = 選択した日

journal.window.stats.section.heading.token.activity.last.days = トークンアクティビティ（過去30日間）

journal.window.stats.tokens.cached.count = { $quantity ->
       *[other] キャッシュ済み{ $count }
    }

journal.window.stats.tokens.day.error = この日のトークンアクティビティは利用できません。

journal.window.stats.tokens.empty = この日のトークンアクティビティはありません。

journal.window.stats.tokens.exact.ids = 正確なモデルID

journal.window.stats.tokens.index.error = 過去30日間の履歴は利用できません。選択した日は引き続き利用できます。

journal.window.stats.tokens.kind.cogitate = 思考の実行（旧形式）

journal.window.stats.tokens.kind.generate = 思考の実行

journal.window.stats.tokens.model.single = この日のモデル（1件）:{ $slot1 }{ $model }。

journal.window.stats.tokens.model.single.unnamed = この日のモデルは1件ですが、名前がありません。

journal.window.stats.tokens.model.single.with.provider = この日のモデル（1件）:{ $slot1 }{ $model }、プロバイダー:{ $slot2 }{ $provider }。

journal.window.stats.tokens.models.empty = この日のモデルはありません。

journal.window.stats.tokens.provider.single = この日のプロバイダー（1件）:{ $slot1 }{ $provider }。

journal.window.stats.tokens.provider.single.unnamed = この日のプロバイダーは1件ですが、名前がありません。

journal.window.stats.tokens.provider.unnamed = プロバイダー名なし

journal.window.stats.tokens.providers.empty = この日のプロバイダーはありません。

journal.window.stats.tokens.request.count = { $quantity ->
       *[other] リクエスト{ $count }件
    }

journal.window.stats.tokens.rollup.count = { $quantity ->
       *[other] { $day }: { $count }トークン
    }

journal.window.stats.tokens.rollup.peak = { $quantity ->
       *[other] ピーク: { $count }トークン
    }

journal.window.stats.tokens.share = その日のトークンの{ $percent }%

journal.window.stats.tokens.token.count = { $quantity ->
       *[other] { $count }トークン
    }

journal.window.stats.totals.audio = 音声の時間

journal.window.stats.totals.days = 合計日数

journal.window.stats.totals.days.unit = 日

journal.window.stats.totals.disk = 日ごとのデータのサイズ

journal.window.stats.totals.disk.unit = ディスク上

journal.window.stats.totals.hours.unit = 時間

journal.window.stats.totals.screen = 画面の時間

journal.window.stats.totals.tokens = 合計トークン

journal.window.stats.totals.tokens.unit = トークン

journal.window.stats.try.again = 再試行

journal.window.stats.visible.text.loading.dashboard.data = ダッシュボードのデータを読み込んでいます…

journal.window.stats.visible.text.loading.token.activity = トークンアクティビティを読み込んでいます…

journal.window.stats.visible.text.models = モデル

journal.window.stats.visible.text.providers = プロバイダー

journal.window.stats.visible.text.since.your.journal.began = ジャーナルが始まってから

journal.window.stats.visible.text.the.chart.shows.the.daily.summary = グラフは1日ごとの集計を示します。選択した日の合計には最新の項目が含まれるため、一時的にグラフと異なる場合があります。

journal.window.stats.visible.text.the.last.days.split.two.ways = アクティビティがある直近30日分のアクティビティ件数（分野別、種類別の順）

journal.window.thinking.accessible.name.provider = プロバイダー

journal.window.thinking.accessible.name.provider.choices = プロバイダーの選択肢

journal.window.thinking.accessible.name.show.the.last = 表示期間

journal.window.thinking.accessible.name.thinking.options = 思考のオプション

journal.window.thinking.accessible.name.thoughts.per.hour.chart.use.the = 1時間あたりの思考回数のグラフ。矢印キーで各バーを読み上げます。

journal.window.thinking.brain.action.local.setup = ローカルセットアップを開く

journal.window.thinking.brain.action.open.thinking = 思考ページを開く

journal.window.thinking.brain.age.d = { $age }日

journal.window.thinking.brain.age.h = { $age }時間

journal.window.thinking.brain.age.m = { $age }分

journal.window.thinking.brain.age.s = { $age }秒

journal.window.thinking.brain.cant.run.local = ジャーナルのコンピューターでは、ローカル思考を実行できません

journal.window.thinking.brain.register.mismatch = サービスの測定値{ $slot1 }{ $register }{ $slot2 }が公開されている値と一致しません

journal.window.thinking.brain.unsupported = コンフィデンシャル処理はwindowsではまだ利用できません

journal.window.thinking.budget.choice.tokens = { $token_budget }トークン

journal.window.thinking.budget.endpoint.current = 思考の余裕{ $token_budget }

journal.window.thinking.budget.key.current = 思考の上限{ $token_budget }

journal.window.thinking.button.label.cancel = キャンセル

journal.window.thinking.button.label.check.again = もう一度確認

journal.window.thinking.button.label.check.setup = セットアップを確認 →

journal.window.thinking.button.label.check.this.key = このキーを確認 →

journal.window.thinking.button.label.choose.claude = Claudeを選ぶ

journal.window.thinking.button.label.choose.gemini = Geminiを選ぶ

journal.window.thinking.button.label.choose.gpt = GPTを選ぶ

journal.window.thinking.button.label.clear.endpoint = エンドポイントを消去

journal.window.thinking.button.label.clear.key = キーを消去

journal.window.thinking.button.label.close = 閉じる

journal.window.thinking.button.label.days = 7日間

journal.window.thinking.button.label.days.variant2 = 30日間

journal.window.thinking.button.label.hours = 24時間

journal.window.thinking.button.label.instructions = 指示

journal.window.thinking.button.label.output = 出力

journal.window.thinking.button.label.run.log = 実行ログ

journal.window.thinking.button.label.runs = 実行

journal.window.thinking.button.label.save.endpoint = エンドポイントを保存

journal.window.thinking.button.label.setup = セットアップ

journal.window.thinking.button.label.thinking = ‹ 思考

journal.window.thinking.button.label.thoughts.per.hour = 1時間あたりの思考回数

journal.window.thinking.button.label.try.again = 再試行

journal.window.thinking.button.label.try.starting.local.again = ローカルの起動を再試行

journal.window.thinking.button.label.turn.on.local = ローカルをオンにする

journal.window.thinking.byo.clear.key.confirm.action = キーを消去

journal.window.thinking.byo.clear.key.confirm.body = 保存した{ $provider }キーをジャーナルから消去し、キーを追加するか別の設定を選ぶまで新しい思考を一時停止します。ジャーナルにすでにあるものはすべてそのまま残り、{ $provider }側でこのキーが取り消されることはありません。

journal.window.thinking.byo.clear.key.confirm.cancel = キーを残す

journal.window.thinking.byo.clear.key.confirm.title = { $provider }キーを消去しますか？

journal.window.thinking.chatgpt.account.signed.in = { $account_email }としてChatGPTにサインイン中

journal.window.thinking.chatgpt.model.lightness = より小さく高速なモデルでも、日々のジャーナルの要約には十分で、利用枠も長持ちします。モデルに長く考えさせる調整オプションはデフォルトでオフです。

journal.window.thinking.chatgpt.signout.confirm.action = サインアウト

journal.window.thinking.chatgpt.signout.confirm.body = もう一度サインインするか別の設定を選ぶまで、思考を一時停止します。ChatGPTとの関連付けは再サインインできる状態で残り、ジャーナルにすでにあるものはすべてそのまま残ります。

journal.window.thinking.chatgpt.signout.confirm.cancel = サインインしたままにする

journal.window.thinking.chatgpt.signout.confirm.title = ChatGPTからサインアウトしますか？

journal.window.thinking.chatgpt.store.unavailable = 今はジャーナルのChatGPTサインイン登録を開けません。このページを再読み込みしてもう一度お試しください。繰り返し発生する場合は、ジャーナルのコンピューターのキーストア（linuxのキーリングなど）が実行中でロック解除されていることを確認してください。

journal.window.thinking.chatgpt.training = ChatGPTの個人向けプランでは、ジャーナルが送信した内容をOpenAIがAIの学習に使う可能性があります。{ $controls_start }ChatGPTのデータコントロール{ $controls_end }で「すべての人のためにモデルを改善する」をオフにできますが、このアプリのような外部アプリにも適用されるかどうかについてOpenAIは明言していません。

journal.window.thinking.chatgpt.unlink.confirm.action = アカウントの関連付けを外す

journal.window.thinking.chatgpt.unlink.confirm.body = もう一度サインインする前に中断しても、思考を一時停止し、ChatGPTアカウントの関連付けをすぐに外します。再サインインできる状態で関連付けを残す場合は、代わりに「サインアウト」を使ってください。

journal.window.thinking.chatgpt.unlink.confirm.body.inactive = もう一度サインインする前に中断しても、ChatGPTアカウントの関連付けをすぐに外します。再サインインできる状態で関連付けを残す場合は、代わりに「サインアウト」を使ってください。

journal.window.thinking.chatgpt.unlink.confirm.body.signed.out = もう一度サインインする前に中断しても、ChatGPTアカウントの関連付けをすぐに外します。

journal.window.thinking.chatgpt.unlink.confirm.cancel = 関連付けを残す

journal.window.thinking.chatgpt.unlink.confirm.title = このChatGPTアカウントの関連付けを外しますか？

journal.window.thinking.column.heading.hour = 時刻

journal.window.thinking.column.heading.older.days = それより前の日

journal.window.thinking.column.heading.recent.days = 最近の日

journal.window.thinking.column.heading.thoughts = 思考

journal.window.thinking.confidential.attestation.checked = コンフィデンシャル処理は準備完了 · { $checked_at }に接続を確認

journal.window.thinking.confidential.attestation.failed.detail.legacy = { $attestation_detail }

journal.window.thinking.confidential.off.body.chatgpt.local.speech = 新しい思考はChatGPTアカウントに戻り、ローカル音声認識が使える場合は音声の文字起こしもジャーナルのコンピューターに戻ります。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.chatgpt.no.speech = 新しい思考はChatGPTアカウントに戻ります。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.chatgpt.pause.speech = 新しい思考はChatGPTアカウントに戻り、コンフィデンシャル処理が再びオンになるかローカル音声認識が使えるようになるまで音声の文字起こしは一時停止します。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.dynamic.chatgpt = 新しい思考はChatGPTアカウントに戻ります。{ $speech_clause }ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.dynamic.endpoint = 新しい思考はカスタムエンドポイントに戻ります。{ $speech_clause }ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.dynamic.key = 新しい思考は{ $provider }キーに戻ります。{ $speech_clause }ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.dynamic.local = 新しい思考はローカルモデルに戻ります。{ $speech_clause }ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.dynamic.pause = 別の思考方法を選ぶまで、新しい思考は一時停止します。{ $speech_clause }ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.endpoint.local.speech = 新しい思考はカスタムエンドポイントに戻り、ローカル音声認識が使える場合は音声の文字起こしもジャーナルのコンピューターに戻ります。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.endpoint.no.speech = 新しい思考はカスタムエンドポイントに戻ります。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.endpoint.pause.speech = 新しい思考はカスタムエンドポイントに戻り、コンフィデンシャル処理が再びオンになるかローカル音声認識が使えるようになるまで音声の文字起こしは一時停止します。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.key.local.speech = 新しい思考は{ $provider }キーに戻り、ローカル音声認識が使える場合は音声の文字起こしもジャーナルのコンピューターに戻ります。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.key.no.speech = 新しい思考は{ $provider }キーに戻ります。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.key.pause.speech = 新しい思考は{ $provider }キーに戻り、コンフィデンシャル処理が再びオンになるかローカル音声認識が使えるようになるまで音声の文字起こしは一時停止します。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.local.local.speech = 新しい思考はローカルモデルに戻り、ローカル音声認識が使える場合は音声の文字起こしもジャーナルのコンピューターに戻ります。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.local.no.speech = 新しい思考はローカルモデルに戻ります。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.local.pause.speech = 新しい思考はローカルモデルに戻り、コンフィデンシャル処理が再びオンになるかローカル音声認識が使えるようになるまで音声の文字起こしは一時停止します。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.pause.local.speech = 別の思考方法を選ぶまで新しい思考は一時停止し、ローカル音声認識が使える場合は音声の文字起こしはジャーナルのコンピューターに戻ります。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.pause.no.speech = 別の思考方法を選ぶまで、新しい思考は一時停止します。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.body.pause.pause.speech = モデルを選ぶかコンフィデンシャル処理を再びオンにするまで新しい思考は一時停止し、コンフィデンシャル処理が再びオンになるかローカル音声認識が使えるようになるまで音声の文字起こしも一時停止します。ジャーナルにすでにあるものはすべてそのまま残ります。ここでオフにしても、サービスポータルの設定は変わりません。

journal.window.thinking.confidential.off.confirm.action.endpoint = オフにしてカスタムエンドポイントを使う

journal.window.thinking.confidential.off.confirm.action.local = オフにしてローカルモデルを使う

journal.window.thinking.confidential.off.confirm.action.pause = オフにして思考を一時停止

journal.window.thinking.confidential.off.confirm.action.provider = オフにして{ $provider }を使う

journal.window.thinking.confidential.off.confirm.keep = オンのままにする

journal.window.thinking.confidential.off.confirm.title = コンフィデンシャル処理をオフにしますか？

journal.window.thinking.confidential.off.receipt.chatgpt = コンフィデンシャル処理はオフです。新しい思考ではChatGPTアカウントを使います。

journal.window.thinking.confidential.off.receipt.endpoint = コンフィデンシャル処理はオフです。新しい思考ではカスタムエンドポイントを使います。

journal.window.thinking.confidential.off.receipt.key = コンフィデンシャル処理はオフです。新しい思考では{ $provider }キーを使います。

journal.window.thinking.confidential.off.receipt.local = コンフィデンシャル処理はオフです。新しい思考ではローカルモデルを使います。

journal.window.thinking.confidential.off.receipt.pause = コンフィデンシャル処理はオフです。モデルを選ぶまで思考は一時停止します。

journal.window.thinking.confidential.off.speech.clause.manual = 文字起こし設定で{ $language }の音声認識ファイルをインストールするまで、{ $language }の文字起こしは待機します。

journal.window.thinking.confidential.off.speech.clause.metered = ジャーナルのコンピューターが従量制課金接続にある間、{ $language }の文字起こしは待機します。文字起こし設定からダウンロードを始めることもできます。

journal.window.thinking.confidential.off.speech.clause.needs.setup = 文字起こし設定で{ $language }の音声認識セットアップを終えるまで、{ $language }に設定された録音は待機します。

journal.window.thinking.confidential.off.speech.clause.ready = 音声の文字起こしはジャーナルのコンピューターに戻ります。

journal.window.thinking.confidential.off.speech.clause.ready.predecessor = 音声の文字起こしは、インストール済みの{ $language }音声認識ファイルを使ってジャーナルのコンピューターに戻ります。

journal.window.thinking.confidential.off.speech.clause.ready.predecessor.update.failed = 音声の文字起こしは、インストール済みの{ $language }音声認識ファイルを使ってジャーナルのコンピューターに戻ります。アップデートが完了しませんでした。文字起こし設定を開いて再試行してください。

journal.window.thinking.confidential.off.speech.clause.suppressed = このジャーナルでは{ $language }の音声認識ファイルがオフになっているため、{ $language }に設定された録音は待機します。

journal.window.thinking.confidential.off.speech.clause.unknown = ジャーナルのコンピューターでローカルの{ $language }音声認識ファイルの準備ができているか確認できなかったため、確認が済むまで{ $language }に設定された録音は待機する可能性があります。

journal.window.thinking.confidential.off.speech.clause.unknown.generic = ジャーナルのコンピューターでローカルの音声認識ファイルの準備ができているか確認できなかったため、確認が済むまで録音は待機する可能性があります。

journal.window.thinking.confidential.off.speech.clause.unsupported.host = ジャーナルのコンピューターは{ $language }をローカルで文字起こしできないため、{ $language }に設定された録音は待機します。

journal.window.thinking.confidential.off.speech.clause.unsupported.language = { $language }の文字起こしは利用できないため、{ $language }に設定された録音は待機します。

journal.window.thinking.confidential.off.speech.clause.will.download.model.only = 音声の文字起こしはジャーナルのコンピューターに戻り、待機中または新しい{ $language }の録音用に、{ $language }のモデルファイル約{ $model_size }とローカルの音声認識ヘルパーをダウンロードします。

journal.window.thinking.confidential.off.speech.clause.will.download.total = 音声の文字起こしはジャーナルのコンピューターに戻り、待機中または新しい{ $language }の録音用に、{ $language }の音声認識ファイル約{ $total_size }をダウンロードします。

journal.window.thinking.confidential.off.speech.clause.will.use.installed = 音声の文字起こしはジャーナルのコンピューターに戻り、{ $language }ではすでにそこにある音声認識ファイルを使います（追加のダウンロードはありません）。

journal.window.thinking.confidential.open.portal = サービスポータルを開く

journal.window.thinking.confidential.setup.status.heading = 状態

journal.window.thinking.confidential.setup.trust.heading = データの扱い

journal.window.thinking.confidential.status.unreachable = 接続できません

journal.window.thinking.copy.a.chatgpt.usage.limit.was.reached = ChatGPTの利用上限に達しました。ChatGPTの設定で利用状況とアプリの上限を確認してください。

journal.window.thinking.copy.a.model.is.running.on.your = ジャーナルのコンピューター上でモデルが実行中です。

journal.window.thinking.copy.a.model.on.your.device = デバイス上のモデル

journal.window.thinking.copy.a.provider = プロバイダー

journal.window.thinking.copy.a.saved.key = 保存済みのキー

journal.window.thinking.copy.active = アクティブ

journal.window.thinking.copy.another.sign.in.finished.first = 別のサインインが先に完了しました。

journal.window.thinking.copy.any.openai.compatible.url.your.server = OpenAI互換の任意のURL。自分のサーバー、自分のルール。

journal.window.thinking.copy.available = 利用可能

journal.window.thinking.copy.bring.your.own.model.sol.pbc = 自分のモデルを持ち込めます。{ $slot1 }が経路に入ることはありません。キーやサインイン登録はジャーナル内に残ります。

journal.window.thinking.copy.can.t.reach.confidential.processing.right = 今はコンフィデンシャル処理に接続できません。何も送信されていません。

journal.window.thinking.copy.can.t.verify = 検証できません

journal.window.thinking.copy.cancel = キャンセル

journal.window.thinking.copy.changing = 変更中

journal.window.thinking.copy.chatgpt.no.longer.accepts.this.journal = ChatGPTはこのジャーナルのサインイン登録を受け付けなくなりました。ChatGPTからやり直してください。

journal.window.thinking.copy.chatgpt.opened.in.a.new.tab = ChatGPTでサインインしてください。サインインが終わると、このページは自動で続行します。

journal.window.thinking.copy.check = 確認

journal.window.thinking.copy.check.again = もう一度確認

journal.window.thinking.copy.check.again.before.changing.local.setup = ローカルセットアップを変更する前にもう一度確認してください。

journal.window.thinking.copy.check.this.key = このキーを確認 →

journal.window.thinking.copy.checking = 確認中

journal.window.thinking.copy.checking.local.setup = ローカルセットアップを確認中

journal.window.thinking.copy.checking.the.hardware = ハードウェアを確認しています…

journal.window.thinking.copy.checking.the.model.before.using.it = 使う前にモデルを確認しています。

journal.window.thinking.copy.checking.the.selected.model.and.your = 選んだモデルとジャーナルのコンピューターを確認しています。

journal.window.thinking.copy.claude.key = Claudeキー

journal.window.thinking.copy.clear.key = キーを消去

journal.window.thinking.copy.confidential.processing = コンフィデンシャル処理

journal.window.thinking.copy.confidential.processing.is.available = コンフィデンシャル処理は利用可能です。

journal.window.thinking.copy.confidential.processing.isn.t.active.for = このサインイン登録ではコンフィデンシャル処理がもうオンになっていないため、ジャーナルは思考をそこへ送信していません。もう一度使えるようにする方法は、サービスポータルで確認できます。その後は、ジャーナルが自動で再び使い始めます。

journal.window.thinking.copy.confidential.processing.isn.t.on.yet = コンフィデンシャル処理はまだオンになっていません。サービスポータルで有効化を完了してください。まだ待機中であれば、あとはジャーナルが自動で完了させます。

journal.window.thinking.copy.continue.with.chatgpt = ChatGPTで続ける

journal.window.thinking.copy.correct.the.local.file.access.problem = ローカルのファイルアクセスに関する問題を修正してから、もう一度確認してください。

journal.window.thinking.copy.couldn.t.check = 確認できませんでした

journal.window.thinking.copy.couldn.t.check.gpu.memory = GPUメモリを確認できませんでした

journal.window.thinking.copy.couldn.t.check.gpu.memory.on = ジャーナルのコンピューターでGPUメモリを確認できませんでした。

journal.window.thinking.copy.couldn.t.check.local.setup = ローカルセットアップを確認できませんでした

journal.window.thinking.copy.couldn.t.check.your.chatgpt.sign = ChatGPTのサインイン登録を確認できませんでした。このページを再読み込みしてもう一度確認してください。

journal.window.thinking.copy.couldn.t.confirm.that.local.processing = ローカル処理が停止したことを確認できませんでした。安全な方法で確認を続けます。

journal.window.thinking.copy.couldn.t.find.a.supported.gpu = ローカル思考に対応したGPUが見つかりませんでした。

journal.window.thinking.copy.couldn.t.finish = 完了できませんでした

journal.window.thinking.copy.couldn.t.finish.the.download.for = ローカル思考のダウンロードを完了できませんでした。もう一度お試しください。

journal.window.thinking.copy.couldn.t.load.your.chatgpt.models = ChatGPTのモデルを読み込めませんでした。このページを再読み込みしてもう一度お試しください。

journal.window.thinking.copy.couldn.t.reach.the.endpoint = エンドポイントに接続できませんでした

journal.window.thinking.copy.couldn.t.reach.your.journal.just = さきほどジャーナルに接続できませんでした。まだ確認しています…

journal.window.thinking.copy.couldn.t.read.gpu.memory.on = ジャーナルのコンピューターでGPUメモリを読み取れませんでした。しばらくしてからもう一度確認してください。

journal.window.thinking.copy.couldn.t.refresh.the.local.status = ローカル状態の確認を更新できませんでした。確認結果が返るまで代わりの処理は開始しません。

journal.window.thinking.copy.couldn.t.save.that.choice.try = その選択を保存できませんでした。しばらくしてからもう一度お試しください。

journal.window.thinking.copy.couldn.t.sign.out.of.chatgpt = ChatGPTからサインアウトできませんでした。しばらくしてからもう一度お試しください。

journal.window.thinking.copy.couldn.t.start.signing.in.try = サインインを開始できませんでした。しばらくしてからもう一度お試しください。

journal.window.thinking.copy.couldn.t.tell.why.local.setup = ローカルセットアップが停止した理由を特定できませんでした。詳細は診断コンソールを確認してください。

journal.window.thinking.copy.couldn.t.verify.the.service.nothing = サービスを検証できませんでした。何も送信されていません。

journal.window.thinking.copy.default = デフォルト

journal.window.thinking.copy.downloading = ダウンロード中

journal.window.thinking.copy.finish.signing.in = サインインを完了

journal.window.thinking.copy.finish.signing.in.with.chatgpt = ChatGPTでのサインインを完了

journal.window.thinking.copy.finish.turning.it.on.in.your = ブラウザでオンにする操作を完了

journal.window.thinking.copy.finishing.the.local.change = ローカルの変更を完了中

journal.window.thinking.copy.gemini.key = Geminiキー

journal.window.thinking.copy.get.a.key = キーを取得 ↗

journal.window.thinking.copy.gpt.key = GPTキー

journal.window.thinking.copy.holding = 保留中

journal.window.thinking.copy.how.it.works = 仕組み

journal.window.thinking.copy.if.it.keeps.failing.start.over = 失敗が続く場合は、ChatGPTからやり直してください。

journal.window.thinking.copy.install = インストール

journal.window.thinking.copy.install.local.model = ローカルモデルをインストール

journal.window.thinking.copy.installation.cancelled = インストールをキャンセルしました

journal.window.thinking.copy.installation.stopped = インストールが停止しました

journal.window.thinking.copy.installing = インストール中

journal.window.thinking.copy.it.didn.t.accept.the.key = キーが受け付けられませんでした

journal.window.thinking.copy.it.didn.t.answer.in.time = 時間内に応答しませんでした

journal.window.thinking.copy.it.rejected.the.request = リクエストが拒否されました

journal.window.thinking.copy.it.sent.back.nothing.usable = 使える応答が返りませんでした

journal.window.thinking.copy.it.will.start.when.your.journal = ジャーナルのコンピューターの準備ができたら開始します。

journal.window.thinking.copy.leave.room.for.the.model.to = モデルが考える余裕を残す

journal.window.thinking.copy.let.the.model.think.longer.before = 回答する前にモデルが長く考えられるようにする

journal.window.thinking.copy.loading = 読み込んでいます…

journal.window.thinking.copy.local = ローカル

journal.window.thinking.copy.local.couldn.t.finish.changing.state = ローカルの状態変更を完了できませんでした

journal.window.thinking.copy.local.setup.didn.t.finish = ローカルセットアップが完了しませんでした

journal.window.thinking.copy.local.setup.stopped.before.it.finished = ローカルセットアップは完了する前に停止しました。

journal.window.thinking.copy.local.status.can.t.be.confirmed = ローカルの状態を確認できません

journal.window.thinking.copy.local.status.can.t.be.read = ローカルの状態を読み取れません

journal.window.thinking.copy.local.status.couldn.t.be.refreshed = ローカルの状態を更新できませんでした

journal.window.thinking.copy.local.thinking.couldn.t.start = ローカル思考を開始できませんでした

journal.window.thinking.copy.local.thinking.is.ready = ローカル思考の準備完了

journal.window.thinking.copy.local.thinking.is.recovering = ローカル思考を復旧中

journal.window.thinking.copy.local.thinking.is.still.running = ローカル思考はまだ実行中です

journal.window.thinking.copy.local.thinking.is.waiting = ローカル思考は待機中です

journal.window.thinking.copy.local.thinking.needs.a.compatible.gpu = ローカル思考には、6 GB以上のGPUメモリを搭載した対応GPUが必要です。

journal.window.thinking.copy.local.thinking.needs.supported.hardware.where = ローカル思考には、ジャーナルがあるコンピューターに対応ハードウェアが必要です。

journal.window.thinking.copy.local.thinking.ran.out.of.memory = ローカル思考のメモリが不足しました

journal.window.thinking.copy.local.thinking.will.stay.in.your = セットアップが完了すると、ローカル思考はジャーナル内に残ります。

journal.window.thinking.copy.local.variant2 = ローカル

journal.window.thinking.copy.manage.chatgpt = ChatGPTを管理

journal.window.thinking.copy.manage.usage = 利用状況を管理

journal.window.thinking.copy.manage.usage.variant2 = 利用状況を管理 ↗

journal.window.thinking.copy.model.id = モデルID

journal.window.thinking.copy.needs.attention = 確認が必要です

journal.window.thinking.copy.no.content.is.retained.no.human = 内容は保持されません · 人が確認することはありません · 学習には使われません

journal.window.thinking.copy.not.on.your.journal.s.computer = ジャーナルのコンピューター上にありませんか？

journal.window.thinking.copy.not.ready = 準備ができていません

journal.window.thinking.copy.not.thinking.yet = まだ思考していません

journal.window.thinking.copy.now = 今

journal.window.thinking.copy.on = オン

journal.window.thinking.copy.on.needs.a.check = オン、要確認

journal.window.thinking.copy.open.the.chatgpt.tab.again = ChatGPTをもう一度開く

journal.window.thinking.copy.open.the.services.portal = サービスポータルを開く

journal.window.thinking.copy.openai.will.see.the.parts.of = OpenAIには、ジャーナルのうち処理に使われる部分が見えます。

journal.window.thinking.copy.opening.your.browser.to.confirm = 確認のためブラウザを開いています…

journal.window.thinking.copy.operated.by.sol.pbc = { $slot1 }が運営

journal.window.thinking.copy.pair.a.device = デバイスをペアリング

journal.window.thinking.copy.pick.a.model.first = 先にモデルを選んでください。

journal.window.thinking.copy.pick.another.provider = 別のプロバイダーを選ぶ

journal.window.thinking.copy.pick.your.provider = プロバイダーを選ぶ

journal.window.thinking.copy.point.processing.at.your.own.endpoint = 処理を自分のエンドポイントに向ける

journal.window.thinking.copy.processing.checks.the.endpoint.works.before = 処理を任せる前に、エンドポイントが動作しているか確認します。接続できない場合はその旨が表示されます。ほかの誰かに黙って切り替わることはありません。

journal.window.thinking.copy.processing.runs.at.the.endpoint.you = 処理は設定したエンドポイントで実行されます。自分のサーバー、自分のルール

journal.window.thinking.copy.processing.with = 処理に使用中:

journal.window.thinking.copy.recovering = 復旧中

journal.window.thinking.copy.refresh = 更新

journal.window.thinking.copy.remember.this.model = このモデルを記憶する

journal.window.thinking.copy.resolving = 解決中

journal.window.thinking.copy.retrying = 再試行中

journal.window.thinking.copy.runs.right.on.your.journal.s = ジャーナルのコンピューター上で直接実行されます。処理のために外に出るものはありません

journal.window.thinking.copy.save.key = キーを保存

journal.window.thinking.copy.saved = 保存済み

journal.window.thinking.copy.setting.up = セットアップ中

journal.window.thinking.copy.sign.in.didn.t.finish.continue = サインインが完了しませんでした。もう一度試すにはChatGPTで続けてください。

journal.window.thinking.copy.sign.in.didn.t.finish.in = 時間内にサインインが完了しませんでした。もう一度試すにはChatGPTで続けてください。

journal.window.thinking.copy.sign.in.finished.but.chatgpt.usage = サインインは完了しましたが、solstoneでのChatGPT利用が許可されませんでした。もう一度ChatGPTで続け、確認が出たら許可してください。

journal.window.thinking.copy.sign.in.was.stopped.in.chatgpt = ChatGPTでサインインが中止されました。もう一度試すにはChatGPTで続けてください。

journal.window.thinking.copy.sign.out = サインアウト

journal.window.thinking.copy.signed.in = サインイン済み

journal.window.thinking.copy.signed.in.to.chatgpt = ChatGPTにサインイン済み

journal.window.thinking.copy.signed.out.of.chatgpt.continue.with = ChatGPTからサインアウトしています。もう一度サインインするにはChatGPTで続けてください。

journal.window.thinking.copy.signed.out.of.chatgpt.sign.in = ChatGPTからサインアウト中 · サインイン →

journal.window.thinking.copy.signed.out.on.this.journal.to = このジャーナルからサインアウトしました。完了するには、ChatGPTの設定でsolstoneとの接続を解除してください。

journal.window.thinking.copy.sol.pbc.runs.the.model.itself = { $slot1 }自身がMicrosoft Azure上のコンフィデンシャルGPUでモデルを実行します。ハードウェアの境界により、クラウドホストは処理内容から除外されます。第三者のAIプロバイダーは経路に入りません。

journal.window.thinking.copy.some.files.needed.for.local.thinking = ローカル思考に必要なファイルの一部がありません。ジャーナルをアップデートしてセットアップをもう一度お試しください。

journal.window.thinking.copy.some.files.needed.for.local.thinking.variant2 = ローカル思考に必要なファイルの一部を検証できませんでした。ジャーナルをアップデートしてセットアップをもう一度お試しください。

journal.window.thinking.copy.something.went.wrong = 問題が発生しました

journal.window.thinking.copy.speech.becomes.text.on.your.device = 音声はこのデバイス上でテキストになります。音声が外に出ることはありません。

journal.window.thinking.copy.start.over.with.chatgpt = ChatGPTからやり直す

journal.window.thinking.copy.starting = 起動しています

journal.window.thinking.copy.starting.a.new.recovery.attempt = 新しい復旧の試行を開始しています。

journal.window.thinking.copy.starting.it.again.shortly = まもなく再び開始します。

journal.window.thinking.copy.starting.local.thinking = ローカル思考を起動しています

journal.window.thinking.copy.switch = 切り替え

journal.window.thinking.copy.switch.how.processing.runs = 処理方法を切り替えますか？

journal.window.thinking.copy.switch.to = 切り替え先:

journal.window.thinking.copy.terms = 利用規約 ↗

journal.window.thinking.copy.that.address.isn.t.from.this = そのアドレスはこのサインインのものではない、または途中で切れています。最後のページのアドレス全体を貼り付けてください。

journal.window.thinking.copy.that.page.s.address = そのページのアドレス

journal.window.thinking.copy.that.s.a.different.chatgpt.account = 前にサインインしていたものとは別のChatGPTアカウントです。アカウントを変更するには、ChatGPTからやり直してください。

journal.window.thinking.copy.the.downloaded.files.couldn.t.be = ダウンロードしたファイルを検証できませんでした。セットアップをもう一度お試しください。

journal.window.thinking.copy.the.gpu.didn.t.have.enough = ローカルモデルを起動するためのGPUの空きメモリが足りませんでした。

journal.window.thinking.copy.the.key.stays.in.your.journal = キーはジャーナル内に残ります。{ $slot1 }が設定したり見たりすることは決してありません。一度貼り付ければ、あとは処理に使われます。

journal.window.thinking.copy.the.local.model.stopped.before.it = ローカルモデルは準備が整う前に停止しました。

journal.window.thinking.copy.the.selected.gpu.has.less.than = 選択したGPUのメモリは、ローカル思考に必要な6 GB未満です。

journal.window.thinking.copy.the.selected.gpu.needs.more.memory = 選択したGPUにはさらにメモリが必要です

journal.window.thinking.copy.the.services.portal.no.longer.recognizes = サービスポータルはこのジャーナルのコンフィデンシャル処理を認識できなくなりました。一度オフにしてから、もう一度オンにしてください。

journal.window.thinking.copy.there.isn.t.enough.free.disk = ローカル思考に必要なディスクの空き容量が足りません。空き容量を確保してからもう一度お試しください。

journal.window.thinking.copy.these.are.the.models.your.chatgpt = これらはChatGPTアカウントで利用できるモデルです。選択はいつでも変更できます。

journal.window.thinking.copy.they.all.work.the.same.in = solstoneではどれも同じように動作します。キーを持っているものを選ぶか、ChatGPTでサインインしてください。

journal.window.thinking.copy.thinking = 思考

journal.window.thinking.copy.thinking.budget = 思考の上限

journal.window.thinking.copy.thinking.may.improve.results.and.it = 思考を長くすると結果が良くなる場合がありますが、ChatGPTの利用枠を早く消費することがあります。処理はオフでもうまく動作するよう調整されています。

journal.window.thinking.copy.thinking.may.improve.results.and.it.variant2 = 思考を長くすると結果が良くなる場合がありますが、プロバイダーの料金が高くなります。処理はオフでもうまく動作するよう調整されています。

journal.window.thinking.copy.thinking.room = 思考の余裕

journal.window.thinking.copy.thinking.works.on.what.goes.into = 思考はジャーナルに入る内容を処理しますが、まだデータを追加するデバイスがペアリングされていません。

journal.window.thinking.copy.this.chatgpt.account.can.t.be = このChatGPTアカウントは処理に使えません。別のアカウントを使うにはChatGPTからやり直すか、別のプロバイダーを選んでください。

journal.window.thinking.copy.this.local.model.isn.t.supported = ジャーナルのコンピューターは、このローカルモデルに対応していません。

journal.window.thinking.copy.transcribe.audio.on.the.service = サービス上で音声を文字起こし

journal.window.thinking.copy.transcription.is.waiting.nothing.is.sent = 文字起こしは待機中です。ジャーナルがこのサービスを検証するまで、何も送信されません。音声はデバイス上に残り、検証に通ったあとで文字起こしされます。

journal.window.thinking.copy.try.checking.again.in.a.moment = しばらくしてからもう一度確認してください。

journal.window.thinking.copy.try.setup.again = セットアップを再試行

journal.window.thinking.copy.try.starting.local.again = ローカルの起動を再試行

journal.window.thinking.copy.trying.local.thinking.again = ローカル思考を再試行しています

journal.window.thinking.copy.tuning = 調整

journal.window.thinking.copy.turn.it.off.any.time.it = いつでもオフにできます。次に話した内容から反映されます。

journal.window.thinking.copy.turn.off = オフにする

journal.window.thinking.copy.turn.on.confidential.processing = コンフィデンシャル処理をオンにする →

journal.window.thinking.copy.turning.it.on.didn.t.finish = 有効化が完了しなかったため、コンフィデンシャル処理はオンになっていません。もう一度オンにしてやり直してください。

journal.window.thinking.copy.unavailable = 利用不可

journal.window.thinking.copy.usage.limit.reached = 利用上限に達しました

journal.window.thinking.copy.use.a.different.key = 別のキーを使う

journal.window.thinking.copy.use.this.lane = このオプションを使う

journal.window.thinking.copy.use.this.model = このモデルを使う

journal.window.thinking.copy.use.your.chatgpt.plan.you.sign = ChatGPTプランを使います。ChatGPTでサインインするため、キーを貼り付ける必要はありません。

journal.window.thinking.copy.using.chatgpt.manage = ChatGPTを使用中 · 管理 →

journal.window.thinking.copy.using.chatgpt.plan = ChatGPTプランを使用中

journal.window.thinking.copy.validating = 検証しています…

journal.window.thinking.copy.verifying = 検証中

journal.window.thinking.copy.waiting = 待機中

journal.window.thinking.copy.waiting.for.chatgpt = ChatGPTを待っています…

journal.window.thinking.copy.waiting.for.current.local.work.to = 現在のローカル処理が終わるのを待っています。

journal.window.thinking.copy.waiting.on = 待機対象:

journal.window.thinking.copy.what.leaves.your.device.the.text = ジャーナルのコンピューターの外に出るもの: モデルが処理するのに必要なテキストと画像、および文字起こし用の音声。ジャーナル自体が外に出ることはありません。

journal.window.thinking.copy.what.leaves.your.device.the.text.variant2 = ジャーナルのコンピューターの外に出るもの: モデルが処理するのに必要なテキストと画像。音声はジャーナルのコンピューター上に残り、そこでテキストになります。

journal.window.thinking.copy.when.you.finish.there.the.last = そちらでの操作が終わると、最後のページは接続できないと表示されます。これは想定どおりの動作です。そのページのアドレス全体をコピーして、ここに貼り付けてください。

journal.window.thinking.copy.which.model.should.processing.use = 処理にどのモデルを使いますか？

journal.window.thinking.copy.which.model.should.your.key.use = キーでどのモデルを使いますか？

journal.window.thinking.copy.while.this.is.off.processing.asks = オフの間、処理はモデルに思考しないよう指示しますが、一部のモデルはそれでも思考します。オンにすると、完了までの余裕を持たせてモデルに思考させます。処理は思考なしでもうまく動作するよう調整されています。

journal.window.thinking.copy.you.can.try.setup.again.when = 準備ができたらセットアップをもう一度お試しください。

journal.window.thinking.copy.your.audio.is.transcribed.on.the = 音声はこのサービス上で文字起こしされます。検証済みの経路で送信して処理し、残しません。コンフィデンシャル処理の使用中はオンです。

journal.window.thinking.copy.your.browser.blocked.the.chatgpt.tab = ブラウザがChatGPTのサインインページをブロックしました。このページのポップアップを許可してから、もう一度お試しください。

journal.window.thinking.copy.your.chatgpt.account.no.longer.offers = 選んだモデルはChatGPTアカウントで提供されなくなりました。別のモデルを選んでください。

journal.window.thinking.copy.your.endpoint = エンドポイント

journal.window.thinking.copy.your.journal.can.t.read.its = ジャーナルがChatGPTのサインイン登録を読み取れません。ChatGPTからやり直してください。

journal.window.thinking.copy.your.journal.is.here.choose.how = ジャーナルの準備はできています。下から処理方法を選んでください。

journal.window.thinking.copy.your.journal.must.verify.the.service = 何かを送信する前に、ジャーナルがサービスを検証する必要があります。検証できない場合、ジャーナルは送信しません。

journal.window.thinking.copy.your.journal.needs.to.re.check = 送信する前に、ジャーナルがサービスをもう一度確認する必要があります。

journal.window.thinking.copy.your.journal.s.computer.can.t = ジャーナルのコンピューターでは、このローカルモデルを実行できません

journal.window.thinking.copy.your.journal.s.computer.doesn.t = ジャーナルのコンピューターには、ローカル思考に十分なメモリがありません。

journal.window.thinking.copy.your.journal.was.busy.try.again = ジャーナルは処理中でした。しばらくしてからもう一度お試しください。

journal.window.thinking.copy.your.journal.was.busy.with.other = ジャーナルはほかの処理中でした

journal.window.thinking.copy.your.own.endpoint = 自分のエンドポイント

journal.window.thinking.copy.your.own.model = 自分のモデル

journal.window.thinking.copy.your.sign.in.doesn.t.have = このサインイン登録にはコンフィデンシャル処理が含まれていません。サービスポータルで入手方法を確認できます。

journal.window.thinking.copy.your.sign.in.s.confidential.processing = このサインイン登録のコンフィデンシャル処理は、すでに別のジャーナルに適用されており、対象は1個だけです。ここで使うには、サービスポータルでほかのジャーナルを切り離してから、ここでもう一度オンにしてください。

journal.window.thinking.disclosure.label.current.template = 現在のテンプレート

journal.window.thinking.disclosure.label.exact.ids = 正確なID

journal.window.thinking.disclosure.label.processing.details = 処理の詳細

journal.window.thinking.disclosure.label.show.the.numbers = 数値を表示

journal.window.thinking.endpoint.clear.confirm.action = エンドポイントを消去

journal.window.thinking.endpoint.clear.confirm.body = エンドポイント設定を外し、思考をローカルモデルに切り替えます（ローカルがセットアップされていない場合は一時停止します）。ジャーナルにすでにあるものはすべてそのまま残ります。

journal.window.thinking.endpoint.clear.confirm.cancel = エンドポイントを残す

journal.window.thinking.endpoint.clear.confirm.title = カスタムエンドポイントを消去しますか？

journal.window.thinking.endpoint.model.image.checking = { $model_name }が画像を読み取れるか確認しています…

journal.window.thinking.endpoint.model.image.not.read = エンドポイントは保存されましたが、{ $model_name }はテスト画像の色を答えられなかったため、画面や写真の説明が失敗したり誤ったりする可能性があります。画像を読み取れるモデルのはずであれば、別のモデルを試してからもう一度保存してください。

journal.window.thinking.endpoint.model.image.unchecked = { $reason ->
        [unreachable] エンドポイントを保存しました。{ $model_name }が画像を読み取れるか確認できませんでした: エンドポイントに接続できませんでした。
        [timeout] エンドポイントを保存しました。{ $model_name }が画像を読み取れるか確認できませんでした: 時間内に応答しませんでした。
        [busy] エンドポイントを保存しました。{ $model_name }が画像を読み取れるか確認できませんでした: ジャーナルはほかの処理中でした。
        [key] エンドポイントを保存しました。{ $model_name }が画像を読み取れるか確認できませんでした: キーが受け付けられませんでした。
        [rejected] エンドポイントを保存しました。{ $model_name }が画像を読み取れるか確認できませんでした: リクエストが拒否されました。
        [unusable] エンドポイントを保存しました。{ $model_name }が画像を読み取れるか確認できませんでした: 使える応答が返りませんでした。
       *[other] エンドポイントを保存しました。{ $model_name }が画像を読み取れるか確認できませんでした: 問題が発生しました。
    }

journal.window.thinking.endpoint.model.image.unchecked.legacy = エンドポイントを保存しました。{ $model_name }が画像を読み取れるか確認できませんでした: { $failure_reason }。

journal.window.thinking.endpoint.model.schema.not.followed = エンドポイントは保存されましたが、{ $model_name }が処理の求める構造化形式で応答しなかったため、ほとんどの処理が失敗します。モデルによっては対応していないサーバーもあります。別のモデルまたはサーバーを試してから、もう一度保存してください。

journal.window.thinking.error.confidential.platform = ジャーナルがある場所では、コンフィデンシャル処理はまだ利用できません。

journal.window.thinking.error.generic = 問題が発生しました。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.error.save = それらの設定を保存できませんでした。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.error.status.generic = 問題が発生しました。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.error.status.save = それらの設定を保存できませんでした。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.error.the.pace.read.stopped.before.it.finished = ペースの読み取りが完了する前に停止しました

journal.window.thinking.error.thoughts.per.hour.couldn.t.be.read = 1時間あたりの思考回数を読み取れませんでした。

journal.window.thinking.field.label.credential = 認証情報

journal.window.thinking.field.label.endpoint.url = エンドポイントURL

journal.window.thinking.field.label.facet = 分野

journal.window.thinking.field.label.journal.day = ジャーナルの日

journal.window.thinking.field.label.key = キー

journal.window.thinking.field.label.model = モデル

journal.window.thinking.field.label.provider = プロバイダー

journal.window.thinking.field.label.served.model = 提供モデル

journal.window.thinking.glance.byo.model = { $model_name }を使用中。追加したキーはジャーナル内に残り、共有されることはありません

journal.window.thinking.glance.byo.provider = 自分のキー · { $provider_name }

journal.window.thinking.glance.lane.confirmed.elapsed = { $lane_label } · { $elapsed }前に準備状況を確認済み

journal.window.thinking.glance.lane.details = { $lane_label }: { $failure_detail }

journal.window.thinking.heading.couldn.t.load.thinking.settings = 思考設定を読み込めませんでした

journal.window.thinking.keys.checking.provider = { $provider_name }でキーを確認しています…

journal.window.thinking.keys.failed.by.reason.v2 = { $reason ->
        [rejected] このキーは使えませんでした: { $provider_name }に受け付けられませんでした。別のキーを貼り付けるか、{ $provider_name }側で修正してからもう一度確認してください。
        [quota] このキーは使えませんでした: { $provider_name }が今は利用枠を超えていると返しました。別のキーを貼り付けるか、{ $provider_name }側で修正してからもう一度確認してください。
        [network] このキーは使えませんでした: { $provider_name }に接続できませんでした。接続を確認してください。別のキーを貼り付けるか、{ $provider_name }側で修正してからもう一度確認してください。
       *[other] このキーは使えませんでした: { $provider_name }を確認できませんでした。別のキーを貼り付けるか、{ $provider_name }側で修正してからもう一度確認してください。
    }

journal.window.thinking.keys.failed.legacy = このキーは使えませんでした: { $failure_reason }。別のキーを貼り付けるか、{ $provider_name }側で修正してからもう一度確認してください。

journal.window.thinking.keys.google.free.use = 無料のGoogleキー（APIの課金がオンになっていないもの）を使うと、ジャーナルが送信した内容をGoogleが製品の改善やAIの学習に使う可能性があり、人が読む可能性もあります。Googleの利用規約では、個人情報、機密情報、センシティブな情報に無料キーを使わないよう定めており、ジャーナルにはその3つすべてが入ることがあります。APIの課金をオンにすることをおすすめします。Googleによると、課金がオンであれば、ジャーナルが送信した内容を製品の改善には使いません。EEA、スイス、英国では、Googleは無料キーにも同じ扱いを適用しています。

journal.window.thinking.keys.in.use.manage = { $provider_name }キーを使用中 · 管理 →

journal.window.thinking.keys.label.provider = { $provider_name }キー

journal.window.thinking.keys.manage.provider = { $provider_name }キーを管理 →

journal.window.thinking.keys.model.absent = { $provider_name }はこのキーに「{ $model_name }」を提供していません。スペルを確認するか、別のモデルIDを試してください。

journal.window.thinking.keys.model.checking = キーで{ $model_name }を確認しています…

journal.window.thinking.keys.model.failed.by.reason.v2 = { $reason ->
        [rejected] キーは使えますが、{ $model_name }が応答しませんでした: { $provider_name }に受け付けられませんでした。
        [quota] キーは使えますが、{ $model_name }が応答しませんでした: { $provider_name }が今は利用枠を超えていると返しました。
        [network] キーは使えますが、{ $model_name }が応答しませんでした: { $provider_name }に接続できませんでした。接続を確認してください。
       *[other] キーは使えますが、{ $model_name }が応答しませんでした: { $provider_name }を確認できませんでした。
    }

journal.window.thinking.keys.model.provider.instructions = { $provider_name }に記載されているとおりにモデルIDを入力してください。保存する前にジャーナルが{ $provider_name }に確認します。あとからいつでも変更できます。

journal.window.thinking.keys.model.restored = { $model_name }を記憶しました。コンフィデンシャル処理はオンのままです。

journal.window.thinking.keys.model.unresponsive.legacy = キーは使えますが、{ $model_name }が応答しませんでした: { $failure_reason }。

journal.window.thinking.keys.openai.endpoint.option = OpenAI APIキーを使います。OpenAI自体に接続します。ほかのOpenAI互換プロバイダーを使うには、{ $endpoint_button }を使ってください。

journal.window.thinking.keys.paste.provider = { $provider_name }キーを貼り付け

journal.window.thinking.keys.provider.processing.terms = { $provider_name }との契約に基づき、{ $provider_name }には、ジャーナルのうち処理に使われる部分が見えます。{ $terms_link }

journal.window.thinking.keys.provider.processing.terms.legacy = { $provider_name }との契約に基づき、{ $provider_name }には、ジャーナルのうち処理に使われる部分が見えます。

journal.window.thinking.keys.reason.network = { $provider_name }に接続できませんでした。接続を確認してください

journal.window.thinking.keys.reason.quota = { $provider_name }が今は利用枠を超えていると返しました

journal.window.thinking.keys.reason.rejected = { $provider_name }に受け付けられませんでした

journal.window.thinking.keys.reason.unknown = { $provider_name }を確認できませんでした

journal.window.thinking.keys.verified.provider = { $provider_name }キーは使えます（{ $checked_at }に確認済み）

journal.window.thinking.keys.worked.date = { $provider_name }キーは{ $checked_at }に動作確認済みです

journal.window.thinking.keys.worked.undated = { $provider_name }キーは前回の確認で動作しました。日付は不明です。

journal.window.thinking.label.thinking.events = 思考イベント

journal.window.thinking.label.tool.calls = ツール呼び出し

journal.window.thinking.lane.attestation.your.journal.must.verify.the.service = 何かを送信する前に、ジャーナルがサービスを検証する必要があります。検証できない場合、ジャーナルは送信しません。

journal.window.thinking.lane.check.failed.keep.active = ローカルセットアップを確認できませんでした。{ $active_lane }は引き続き使えます。

journal.window.thinking.lane.claims.no.content.is.retained.no.human = 内容は保持されません · 人が確認することはありません · 学習には使われません

journal.window.thinking.lane.current.can.continue = { $active_lane }は引き続き使えます。

journal.window.thinking.lane.description.model.requests.stay.on.your.journal = モデルへのリクエストはジャーナルのコンピューター上にとどまります。

journal.window.thinking.lane.description.sol.pbc.runs.the.model.on = { $slot1 }がコンフィデンシャルGPUでモデルを実行します。

journal.window.thinking.lane.description.your.journal.sends.model.requests.to = ジャーナルは、選択したプロバイダーまたはエンドポイントにモデルへのリクエストを送信します。プロバイダーキーはジャーナル内に残ります。

journal.window.thinking.lane.early.access.the.services.portal.shows.how.to = サービスポータルで入手方法を確認できます。

journal.window.thinking.lane.egress.when.it.s.on.the.thinking = オンの間、思考はデバイスの外に出ます。ジャーナル自体が外に出ることはありません。

journal.window.thinking.lane.endpoint.check = { $active_lane }でエンドポイントを確認してから、もう一度お試しください。

journal.window.thinking.lane.fact.byo.computer = ローカルの思考モデルなし · 音声はローカルのまま

journal.window.thinking.lane.fact.byo.where = 選択したプロバイダーまたはエンドポイント

journal.window.thinking.lane.fact.computer.label = ジャーナルのコンピューター上

journal.window.thinking.lane.fact.confidential.computer = ローカルの思考モデルなし

journal.window.thinking.lane.fact.confidential.where = sol pbcが運営するコンフィデンシャルGPU

journal.window.thinking.lane.fact.local.computer = 実行中はメモリを数GB使用 · 音声はローカルのまま

journal.window.thinking.lane.fact.local.where = ジャーナルのコンピューター上にとどまる

journal.window.thinking.lane.fact.where.label = 思考の実行場所

journal.window.thinking.lane.heading.confidential.processing = コンフィデンシャル処理

journal.window.thinking.lane.label.byo.short = 自分のモデル

journal.window.thinking.lane.label.confidential.processing = コンフィデンシャル処理

journal.window.thinking.lane.label.local = ローカル

journal.window.thinking.lane.label.your.own.model = 自分のモデル

journal.window.thinking.lane.languages.confidential = コンフィデンシャル処理は同じモデルを使っており、各言語での得意分野も同じです。

journal.window.thinking.lane.languages.local = ローカルモデルがいちばん得意なのは英語、スペイン語、フランス語、イタリア語、中国語です。ほかの言語では間違いが増え、タイ語とミャンマー語では誤ることが多くなります。自分のモデルにはそれぞれ得意な言語があります。

journal.window.thinking.lane.mechanism.sol.pbc.runs.the.model.itself = { $slot1 }自身がMicrosoft Azure上のコンフィデンシャルGPUでモデルを実行します。ハードウェアの境界により、クラウドホストは処理内容から除外されます。第三者のAIプロバイダーは経路に入りません。

journal.window.thinking.lane.retry.or.use.active = もう一度試すか、{ $active_lane }を使ってください。

journal.window.thinking.lane.schedule.display = 使っていない時間帯 · ディスプレイのスリープ中

journal.window.thinking.lane.schedule.paused = 使っていない時間帯 · 一時停止中

journal.window.thinking.lane.schedule.realtime = すぐに実行

journal.window.thinking.lane.schedule.window = 使っていない時間帯 · { $start }～{ $end }

journal.window.thinking.lane.sub.on.your.journal.s.computer = ジャーナルのコンピューター上

journal.window.thinking.lane.sub.operated.by.sol.pbc = { $slot1 }が運営

journal.window.thinking.lane.sub.your.key.or.your.own.endpoint = ChatGPTプラン、プロバイダーキー、またはエンドポイント

journal.window.thinking.lane.switch.byo = 処理には自分のモデルが使われます。{ $saved_setup }はそのまま残っています。

journal.window.thinking.lane.switch.keep.current = { $current_setup }を使い続ける

journal.window.thinking.lane.switch.local = 処理はジャーナルのコンピューター上で直接実行されます。{ $current_setup }の設定は保存されたままです。いつでも切り替えられます。

journal.window.thinking.lane.switch.local.from.endpoint = 処理はジャーナルのコンピューター上で直接実行されます。エンドポイントは保存されたままです。いつでも切り替えられます。

journal.window.thinking.lane.unsupported.keep.active = ジャーナルのコンピューターには対応するGPUがないため、ローカルモデルでは動作が遅すぎます。{ $active_lane }は引き続き使えます。

journal.window.thinking.link.label.minimum.requirements = 最低要件 ↗

journal.window.thinking.local.download.quantity = { $received }{ $slot1 }{ $slot2 } /{ $slot3 }{ $total }{ $slot4 }{ $slot5 }

journal.window.thinking.local.hardware.gpu.required = ジャーナルのコンピューターでは、まだローカルモデルを実行できません。対応GPUが必要です。

journal.window.thinking.local.install.button.sized = ローカルモデルをインストール（{ $size }）

journal.window.thinking.local.install.note.sized = ジャーナルのコンピューターに約{ $size }ダウンロードします。思考の方法が自動で切り替わることはなく、ジャーナル内から削除することはできません。

journal.window.thinking.local.install.note.unsized = ジャーナルのコンピューターにローカルモデルをダウンロードします。思考の方法が自動で切り替わることはなく、ジャーナル内から削除することはできません。

journal.window.thinking.local.requirements.or.own.model = { $requirements_link }、または{ $own_model_button }を使う

journal.window.thinking.local.standby.battery.pill = バッテリー駆動中

journal.window.thinking.local.standby.battery.reason = ジャーナルのコンピューターが電源に接続されるまで、ローカルモデルはメモリから解放されています。

journal.window.thinking.local.standby.battery.verdict = バッテリー駆動中は一時停止

journal.window.thinking.local.standby.deferred.pill = 使っていない時間帯

journal.window.thinking.local.standby.deferred.reason = メモリを空けておくため、ローカルモデルはメモリから解放されています。使っていない時間帯が始まると自動で読み込みます。

journal.window.thinking.local.standby.deferred.verdict = 使っていない時間帯を待っています

journal.window.thinking.local.standby.idle.pill = 待機中

journal.window.thinking.local.standby.idle.reason = 最新の状態になっている間、ローカルモデルはメモリを解放しています。新しい作業が入ると自動で読み込みます。

journal.window.thinking.local.standby.idle.verdict = 待機中のためメモリから解放済み

journal.window.thinking.local.standby.paused.pill = 一時停止中

journal.window.thinking.local.standby.paused.reason = 下の「使っていない時間帯」ルールを1個以上オンにしてください。オンにしないと処理は一時停止したままになります。

journal.window.thinking.local.standby.paused.verdict = 使っていない時間帯の処理は一時停止中

journal.window.thinking.local.status.endpoint = エンドポイント

journal.window.thinking.notice.check.again.after.the.local.service = ローカルサービスが落ち着いてからもう一度確認してください。

journal.window.thinking.notice.choose.another.thinking.option = 別の思考のオプションを選んでください。

journal.window.thinking.notice.finish.local.setup.before.turning.on = ローカル思考をオンにする前に、ローカルセットアップを完了してください。

journal.window.thinking.notice.local.thinking.will.stay.in.your = モデルの準備ができると、ローカル思考はジャーナル内に残ります。

journal.window.thinking.notice.try.checking.again.in.a.moment = しばらくしてからもう一度確認してください。

journal.window.thinking.notice.you.re.pointed.at.your.own = 自分のエンドポイントが指定されています。同梱モデルを実行するには消去してください

journal.window.thinking.option.label.all = すべて

journal.window.thinking.option.label.claude = Claude

journal.window.thinking.option.label.gemini = Gemini

journal.window.thinking.option.label.gpt = GPT

journal.window.thinking.pace.counted.through = { $through_time }時点の集計です。

journal.window.thinking.pace.counted.through.with.thoughts = { $thoughts_quantity ->
       *[other] { $through_time }時点の集計です。今の時間帯ではこれまでに思考{ $thoughts_count }回。
    }

journal.window.thinking.pace.day.summary = { $day_quantity ->
       *[other] { $period }: 通常の1時間で思考{ $day_count }回（{ $hours_quantity ->
       *[other] { $hours_count }時間
    }の思考で合計{ $thoughts_quantity ->
       *[other] { $thoughts_count }回
    }、うち{ $older_share }はそれより前の日について）
    }

journal.window.thinking.pace.first.hour.thoughts = { $thoughts_quantity ->
       *[other] ジャーナルは思考中です。今の時間帯ではこれまでに思考{ $thoughts_count }回。この時間帯が終わるとペースがここに表示されます。
    }

journal.window.thinking.pace.glance.typical.thoughts = { $thoughts_quantity ->
       *[other] 過去24時間の通常の1時間で思考{ $thoughts_count }回 →
    }

journal.window.thinking.pace.hour.summary = { $thoughts_quantity ->
       *[other] { $period }: 思考{ $thoughts_count }回（うち{ $older_quantity ->
       *[other] { $older_count }回
    }はそれより前の日について）
    }

journal.window.thinking.pace.none.finished.hours = { $hours_quantity ->
       *[other] 過去{ $hours_count }時間で完了したものはありません。
    }

journal.window.thinking.pace.period.none.finished = { $period }: 完了したものなし

journal.window.thinking.pace.thinking.hours = { $hours_quantity ->
       *[other] 思考していた通常の1時間あたりの回数です。過去{ $hours_count }時間のうち{ $finished_quantity ->
       *[other] { $finished_count }時間
    }で思考が完了しました。
    }

journal.window.thinking.pace.typical.level = 通常は{ $level }

journal.window.thinking.pace.unfinished.share = 実行したもののうち{ $share }

journal.window.thinking.pressure.dismiss = 閉じる

journal.window.thinking.pressure.local.body = 最近のローカル思考の実行がいくつか完了しませんでした。使っていない時間帯に処理を移すか、ジャーナルのコンピューターの外のオプションに切り替えるか、使っていないコンピューターでジャーナルを実行できます。

journal.window.thinking.pressure.local.body.gpu = ローカルモデルを起動するためのGPUの空きメモリが足りませんでした。使っていない時間帯に処理を移すか、ジャーナルのコンピューターの外のオプションに切り替えるか、使っていないコンピューターでジャーナルを実行できます。

journal.window.thinking.pressure.local.heading = ジャーナルのコンピューターでローカル思考の負荷が高くなっています

journal.window.thinking.pressure.local.primary = 使っていない時間帯を設定

journal.window.thinking.pressure.local.secondary = ジャーナルのコンピューターの外のオプションを見る

journal.window.thinking.pressure.local.tertiary = 使っていないコンピューターを使う

journal.window.thinking.pressure.stt.body.fallback = 空きメモリを待っている間、ローカル音声文字起こしを一時停止しています。録音は無事です。メモリが空くと遅れを取り戻します。コンフィデンシャル処理を開いてジャーナルのコンピューターの外で文字起こしすることもできます。

journal.window.thinking.pressure.stt.body.measured = 空きメモリが{ $floor } GBを下回ったため（空き{ $available } GB）、ローカル音声文字起こしを一時停止しています。録音は無事です。メモリが空くと遅れを取り戻します。コンフィデンシャル処理を開いてジャーナルのコンピューターの外で文字起こしすることもできます。

journal.window.thinking.pressure.stt.heading = 音声文字起こしはメモリが空くのを待っています

journal.window.thinking.pressure.stt.primary = コンフィデンシャル処理を開く

journal.window.thinking.pressure.stt.secondary = 使っていないコンピューターにジャーナルを移す

journal.window.thinking.provider.local = ローカル

journal.window.thinking.response.error.confidential.off.status = コンフィデンシャル処理をオフにできませんでした。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.response.error.confidential.on.status = コンフィデンシャル処理をオンにできませんでした。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.response.error.key.check.status = キーを確認できませんでした。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.response.error.log.unconfirmed.status = 変更は保存されましたが、ジャーナルがログの項目を確認できませんでした。ジャーナルの状態を確認してください。

journal.window.thinking.run.read.activities = { $quantity ->
       *[other] { $day }のアクティビティ{ $count }件を読み込みました。
    }

journal.window.thinking.run.read.activities.since = { $quantity ->
       *[other] { $day }のアクティビティ{ $count }件と、{ $start_time }以降にジャーナルが処理した内容を読み込みました。
    }

journal.window.thinking.run.read.activities.stories = { $quantity ->
       *[other] { $day }のアクティビティ{ $count }件と、そのうち{ $stories }件のまとめの文章全体を読み込みました。
    }

journal.window.thinking.run.read.entries = { $quantity ->
       *[other] { $day }の項目{ $count }件を読み込みました。
    }

journal.window.thinking.run.read.incomplete = その日の内容をすべて読み取ることはできませんでした。

journal.window.thinking.runs.all.completed = { $runs_quantity ->
       *[other] この日の実行{ $runs_count }回がすべて完了しました。
    }

journal.window.thinking.runs.answer.truncated = 回答が完了する前にモデルが上限に達しました。

journal.window.thinking.runs.column.facet = 分野

journal.window.thinking.runs.column.model = モデル

journal.window.thinking.runs.column.output = 出力

journal.window.thinking.runs.column.provider = プロバイダー

journal.window.thinking.runs.column.ran = 実行日時

journal.window.thinking.runs.column.runtime = 所要時間

journal.window.thinking.runs.column.status = 状態

journal.window.thinking.runs.confirmation.time = 最終確認: { $confirmation_time }

journal.window.thinking.runs.day.none.in.facet = { $runs_quantity ->
       *[other] この日の実行は{ $runs_count }回で、{ $facet_name }にはありません。
    }

journal.window.thinking.runs.facet.all.completed = { $runs_quantity ->
       *[other] この日の{ $facet_name }の実行{ $runs_count }回がすべて完了しました。
    }

journal.window.thinking.runs.failed.total = { $failed_quantity ->
       *[other] { $failed_count }回が失敗
    }

journal.window.thinking.runs.filter.failed.only = 失敗した実行のみ

journal.window.thinking.runs.group.completed = { $runs_quantity ->
       *[other] { $talent_name }の実行{ $runs_count }回が完了しました。
    }

journal.window.thinking.runs.group.completed.duration = { $runs_quantity ->
       *[other] { $talent_name }の実行{ $runs_count }回が完了しました（各{ $duration }）。
    }

journal.window.thinking.runs.group.completed.model = { $runs_quantity ->
       *[other] { $model_name }で{ $talent_name }の実行{ $runs_count }回が完了しました。
    }

journal.window.thinking.runs.group.completed.model.duration = { $runs_quantity ->
       *[other] { $model_name }で{ $talent_name }の実行{ $runs_count }回が完了しました（各{ $duration }）。
    }

journal.window.thinking.runs.group.failed = { $runs_quantity ->
       *[other] { $talent_name }の実行{ $runs_count }回が失敗しました。
    }

journal.window.thinking.runs.group.failed.duration = { $runs_quantity ->
       *[other] { $talent_name }の実行{ $runs_count }回が失敗しました（各{ $duration }）。
    }

journal.window.thinking.runs.group.failed.model = { $runs_quantity ->
       *[other] { $model_name }で{ $talent_name }の実行{ $runs_count }回が失敗しました。
    }

journal.window.thinking.runs.group.failed.model.duration = { $runs_quantity ->
       *[other] { $model_name }で{ $talent_name }の実行{ $runs_count }回が失敗しました（各{ $duration }）。
    }

journal.window.thinking.runs.group.model.line = { $model_name }で実行しました。

journal.window.thinking.runs.group.running = { $runs_quantity ->
       *[other] { $talent_name }の実行{ $runs_count }回がまだ実行中です。
    }

journal.window.thinking.runs.group.running.model = { $runs_quantity ->
       *[other] { $model_name }で{ $talent_name }の実行{ $runs_count }回がまだ実行中です。
    }

journal.window.thinking.runs.group.summary.model = { $runs_quantity ->
       *[other] { $model_name }での{ $talent_name }の実行{ $runs_count }回。
    }

journal.window.thinking.runs.group.summary.model.duration = { $runs_quantity ->
       *[other] { $model_name }での{ $talent_name }の実行{ $runs_count }回（各{ $duration }）。
    }

journal.window.thinking.runs.group.total.and.failed = { $runs_quantity ->
       *[other] 実行{ $runs_count }回 · { $failed_quantity ->
       *[other] 失敗{ $failed_count }回
    }
    }

journal.window.thinking.runs.none.for.facet = この日の実行に{ $facet_name }を含むものはありません。

journal.window.thinking.runs.show.more = { $next_quantity ->
       *[other] さらに{ $next_count }回を表示 · 残り{ $remaining_quantity ->
       *[other] { $remaining_count }回
    }
    }

journal.window.thinking.runs.status.completed = 完了

journal.window.thinking.runs.status.failed = 失敗

journal.window.thinking.runs.status.running = 実行中

journal.window.thinking.runs.status.unknown = 不明

journal.window.thinking.runs.talent.exact.id = 正確なID: { $talent_id }

journal.window.thinking.runs.total = { $runs_quantity ->
       *[other] 実行{ $runs_count }回
    }

journal.window.thinking.runs.updated.days.reason = これらの日は、前回の1日の思考のあとに何かが追加または変更されたか、まだ完了していません。

journal.window.thinking.runs.updated.days.summary = { $quantity ->
       *[other] 思考がまだ{ $count }日分に追いついていません
    }

journal.window.thinking.runs.updated.days.year = { $quantity ->
       *[other] { $year }年 · { $count }日分
    }

journal.window.thinking.schedule.awake.mac.desktop = この時間帯にジャーナルが処理するのは、macがスリープしていない間だけです。システム設定を開き、「エネルギー」を選んで、「ディスプレイがオフのときに自動でスリープさせない」をオンにしてください。バックグラウンドでの短い復帰中、ジャーナルはモデルの作業を保留にします。

journal.window.thinking.schedule.awake.mac.laptop = この時間帯にジャーナルが処理するのは、macがスリープしていない間だけです。システム設定を開き、「バッテリー」、「オプション」の順に選んで、「電源アダプタ使用時はディスプレイがオフのときに自動でスリープさせない」をオンにしてください（電源に接続し、画面を開いたままのときに動作します）。バックグラウンドでの短い復帰中、ジャーナルはモデルの作業を保留にします。

journal.window.thinking.schedule.awake.other = この時間帯にジャーナルが処理するのは、ジャーナルのコンピューターがスリープしていない間だけです。

journal.window.thinking.schedule.battery.label = バッテリー駆動中は処理を一時停止

journal.window.thinking.schedule.battery.note = ジャーナルのコンピューターが電源に接続されるまで、思考を保留にし、ローカルモデルをメモリから解放します。

journal.window.thinking.schedule.display.label = ディスプレイのスリープ中

journal.window.thinking.schedule.display.sub = ディスプレイがオフになってから2分待って開始します。

journal.window.thinking.schedule.display.windows = ディスプレイのスリープ検出はwindowsではまだ利用できません。

journal.window.thinking.schedule.heading = ジャーナルが処理する時間帯

journal.window.thinking.schedule.intro = 使っていない時間帯に処理を移したり、最新の状態のときにローカルモデルをメモリから解放したりすることで、日中のジャーナルのコンピューターを静かに保てます。

journal.window.thinking.schedule.mode.deferred.label = 使っていない時間帯のみ

journal.window.thinking.schedule.mode.deferred.sub = 下のルールのいずれかが当てはまるまで処理を保留します。

journal.window.thinking.schedule.mode.realtime.label = すぐに実行

journal.window.thinking.schedule.mode.realtime.sub = 新しい録音と画面が届いたらすぐに処理します。

journal.window.thinking.schedule.no.active.rule = 使っていない時間帯のルールを1個以上オンにしてください。オンにしないと処理は一時停止したままになります。

journal.window.thinking.schedule.save = スケジュールを保存

journal.window.thinking.schedule.save.error = スケジュールを保存できませんでした。もう一度お試しください。

journal.window.thinking.schedule.saved = スケジュールを保存しました。

journal.window.thinking.schedule.unload.label = 思考していないときはローカルモデルをメモリから解放する

journal.window.thinking.schedule.unload.note = 待機中の状態が10分続くか、使っていない時間帯でなくなると、ローカルモデルのメモリを解放し、必要なときに自動で読み込み直します。

journal.window.thinking.schedule.window.from = から

journal.window.thinking.schedule.window.label = 毎日の指定時間帯

journal.window.thinking.schedule.window.same.time = 開始時刻と終了時刻は別の時刻にしてください。同じだと時間帯が閉じられたままになります。

journal.window.thinking.schedule.window.to = まで

journal.window.thinking.section.heading.claude = Claude

journal.window.thinking.section.heading.gemini = Gemini

journal.window.thinking.section.heading.gpt = GPT

journal.window.thinking.section.heading.local = ローカル

journal.window.thinking.section.heading.run.instructions = 実行の指示

journal.window.thinking.section.heading.runs = 実行

journal.window.thinking.section.heading.saved.request = 保存されたリクエスト

journal.window.thinking.section.heading.thoughts.per.hour = 1時間あたりの思考回数

journal.window.thinking.section.heading.where.the.thinking.happens = 思考を実行する場所

journal.window.thinking.section.heading.your.journal.s.computer.can.t = ジャーナルのコンピューターでは、ローカル思考を実行できません

journal.window.thinking.setup.spare.body = 使っていないデスクトップや常時稼働のコンピューターでジャーナルを実行し、このコンピューターからネットワーク経由で接続することもできます。まずここでセットアップを終えるか、代わりにそのコンピューターに直接solstoneをインストールしてください。

journal.window.thinking.setup.spare.summary = 代わりに、使っていないコンピューターをジャーナルに使いますか？

journal.window.thinking.spare.footer.link = 使っていないコンピューターでジャーナルを実行 →

journal.window.thinking.spare.footer.prompt = ふだん使いのコンピューターにまったく負荷をかけたくないですか？

journal.window.thinking.spare.heading = 使っていないコンピューターでジャーナルを実行

journal.window.thinking.spare.intro = ふだん使いのコンピューターを軽く保ったままネットワーク経由で接続し、ジャーナルは自宅の古いデスクトップや常時稼働のコンピューター上で動かせます。ジャーナルは非公開で、自分だけのものです。

journal.window.thinking.spare.step1.action = バックアップ画面を開く

journal.window.thinking.spare.step1.body = 履歴がきれいに移るよう、暗号化バックアップをオンにして復旧キーを保存してください。

journal.window.thinking.spare.step1.heading = 1. このジャーナルをバックアップ

journal.window.thinking.spare.step2.action = インストールガイドを開く

journal.window.thinking.spare.step2.body = 使っていないコンピューターにsolstoneをインストールし、セットアップ時に「バックアップから復元」を選んでください。

journal.window.thinking.spare.step2.heading = 2. 使っていないコンピューターにsolstoneをインストール

journal.window.thinking.spare.step3.body = 使っていないコンピューターが動き出したら、そこでネットワークを開いてふだん使いのコンピューターをペアリングします。ネットワーク経由でジャーナルを読んだり検索したり、ジャーナルと共有したりできるようになります。

journal.window.thinking.spare.step3.heading = 3. ふだん使いのコンピューターをペアリング

journal.window.thinking.status.active = アクティブ

journal.window.thinking.status.off = オフ

journal.window.thinking.status.text.about.older.days = それより前の日について

journal.window.thinking.status.text.add.a.key.or.endpoint = またはキーやエンドポイントを使う →

journal.window.thinking.status.text.continue.in.browser = ブラウザで続ける →

journal.window.thinking.status.text.details = 詳細 →

journal.window.thinking.status.text.downloading.the.local.model = ローカルモデルをダウンロードしています。

journal.window.thinking.status.text.manage = 管理 →

journal.window.thinking.status.text.manage.endpoint = エンドポイントを管理 →

journal.window.thinking.status.text.no.busy.hour.yet = 活動が多い時間帯はまだありません

journal.window.thinking.status.text.not.available = 利用不可

journal.window.thinking.status.text.not.in.use.while.confidential.processing = コンフィデンシャル処理がオンの間は使われません。

journal.window.thinking.status.text.not.in.use.while.your.own = 自分のエンドポイントが設定されている間は使われません。

journal.window.thinking.status.text.of.the.thinking.was.about.older = の思考がそれより前の日についてでした

journal.window.thinking.status.text.older.days = それより前の日

journal.window.thinking.status.text.one.at.a.time.the.one = 一度に1つだけです。点が付いているものが今アクティブです。

journal.window.thinking.status.text.pick.a.different.provider = ‹ 別のプロバイダーを選ぶ

journal.window.thinking.status.text.pick.one.of.these.or.choose = この中から1つ選ぶか、あとで選んでください。

journal.window.thinking.status.text.pick.one.use.local.when.it = 1つ選んでください: ジャーナルのコンピューターでローカル実行、コンフィデンシャル処理、または自分のモデルを接続。

journal.window.thinking.status.text.recent.days = 最近の日

journal.window.thinking.status.text.right.now = 現在

journal.window.thinking.status.text.run.a.thinking.model.right.in = ジャーナル内で思考モデルを直接実行します。

journal.window.thinking.status.text.set.up = セットアップ →

journal.window.thinking.status.text.set.up.the.bundled.model = 同梱モデルをセットアップ →

journal.window.thinking.status.text.thinking = ‹ 思考

journal.window.thinking.status.text.thoughts.that.day = その日の思考回数

journal.window.thinking.status.text.turn.off.confidential.processing.first.then = 先にコンフィデンシャル処理をオフにしてから、同梱のローカルモデルに切り替えてください。

journal.window.thinking.status.text.turn.on.local = ローカルをオンにする →

journal.window.thinking.status.text.typical.hour = 通常の1時間

journal.window.thinking.status.text.use.a.google.ai.studio.key = Google AI Studioのキーを使います。

journal.window.thinking.status.text.using.endpoint.manage = エンドポイントを使用中 · 管理 →

journal.window.thinking.status.text.you.can.switch.back.anytime = いつでも元に戻せます。

journal.window.thinking.status.text.you.re.pointed.at.your.own = 自分のエンドポイントが指定されています。同梱モデルを実行するには消去してください

journal.window.thinking.status.text.your.journal.hasn.t.finished.any = 過去30日間で、ジャーナルの思考はまだ完了していません。完了すると、ここにペースが表示されます。

journal.window.thinking.sub.bundled.local.thinking.isn.t.available = 同梱のローカル思考は、ジャーナルがある場所では利用できません。

journal.window.thinking.sub.checking.local.readiness = ローカルの準備状況を確認しています。

journal.window.thinking.sub.couldn.t.check.local.setup = ローカルセットアップを確認できませんでした

journal.window.thinking.sub.couldn.t.get.local.thinking.ready = ローカル思考を準備できませんでした

journal.window.thinking.sub.local.setup.is.not.finished.yet = ローカルセットアップが完了していません

journal.window.thinking.sub.local.thinking.isn.t.ready.yet = ローカル思考はまだ準備ができていません

journal.window.thinking.sub.setting.up.a.local.model = ローカルモデルをセットアップしています…

journal.window.thinking.sub.starting.the.local.model = ローカルモデルを起動しています…

journal.window.thinking.sub.you.re.pointed.at.your.own = 自分のエンドポイントが指定されています

journal.window.thinking.sub.your.journal.s.computer.can.run = ジャーナルのコンピューターはローカルモデルを実行できます

journal.window.thinking.sub.your.journal.s.computer.can.t = ジャーナルのコンピューターではまだ実行できません

journal.window.thinking.sub.your.journal.s.computer.can.t.variant2 = ジャーナルのコンピューターでは、ローカル思考を実行できません

journal.window.thinking.sub.your.journal.s.computer.needs.more = ジャーナルのコンピューターには、ローカル思考のためのメモリがさらに必要です

journal.window.thinking.sub.your.own.endpoint.didn.t.answer = 自分のエンドポイントが応答しませんでした

journal.window.thinking.text.loading.thinking.settings = 思考設定を読み込んでいます…

journal.window.thinking.thinking.brain.headline.can.t.reach.confidential.processing.right = 今はコンフィデンシャル処理に接続できません

journal.window.thinking.thinking.brain.headline.checking.on.thinking = 思考を確認中

journal.window.thinking.thinking.brain.headline.confidential.processing.isn.t.active.for = コンフィデンシャル処理はこのサインイン登録ではオンになっていません

journal.window.thinking.thinking.brain.headline.local.thinking.isn.t.running = ローカル思考は実行されていません

journal.window.thinking.thinking.brain.headline.setting.up.local.thinking = ローカル思考をセットアップ中

journal.window.thinking.thinking.brain.headline.thinking.is.ready = 思考の準備ができました

journal.window.thinking.thinking.brain.headline.thinking.isn.t.set.up.yet = 思考はまだセットアップされていません

journal.window.thinking.thinking.brain.headline.thinking.needs.attention = 思考の確認が必要です

journal.window.thinking.thinking.brain.headline.thinking.status.unavailable = 思考の状態を確認できません

journal.window.thinking.thinking.brain.reason.a.check.is.already.running = 確認はすでに実行中です

journal.window.thinking.thinking.brain.reason.chatgpt.usage.limit.reached = ChatGPTの利用上限に達しました

journal.window.thinking.thinking.brain.reason.checking.now = 今確認しています

journal.window.thinking.thinking.brain.reason.confidential.processing.isn.t.active.for = コンフィデンシャル処理はこのサインイン登録ではオンになっていません

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.model = モデルに接続できませんでした

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.provider = プロバイダーに接続できませんでした

journal.window.thinking.thinking.brain.reason.couldn.t.reach.the.service.to = 検証のためにサービスに接続できませんでした

journal.window.thinking.thinking.brain.reason.hardware.verification.is.unavailable = ハードウェアの検証は利用できません

journal.window.thinking.thinking.brain.reason.it.needs.supported.hardware = 対応ハードウェアが必要です

journal.window.thinking.thinking.brain.reason.no.key.added.yet = キーはまだ追加されていません

journal.window.thinking.thinking.brain.reason.not.checked.yet = まだ確認していません

journal.window.thinking.thinking.brain.reason.nothing.chosen.yet = まだ何も選ばれていません

journal.window.thinking.thinking.brain.reason.ok = OK

journal.window.thinking.thinking.brain.reason.signed.out.of.chatgpt = ChatGPTからサインアウト中

journal.window.thinking.thinking.brain.reason.the.answer.couldn.t.be.read = 応答を読み取れませんでした

journal.window.thinking.thinking.brain.reason.the.check.couldn.t.finish = 確認を完了できませんでした

journal.window.thinking.thinking.brain.reason.the.check.was.cut.short = 確認が途中で中断されました

journal.window.thinking.thinking.brain.reason.the.key.was.refused = キーが拒否されました

journal.window.thinking.thinking.brain.reason.the.last.check.can.t.be = 前回の確認結果を読み取れません

journal.window.thinking.thinking.brain.reason.the.last.check.didn.t.finish = 前回の確認は完了しませんでした

journal.window.thinking.thinking.brain.reason.the.last.check.is.out.of = 前回の確認結果は古くなっています

journal.window.thinking.thinking.brain.reason.the.last.check.was.interrupted = 前回の確認が中断されました

journal.window.thinking.thinking.brain.reason.the.local.model.changed.since.it = 確認後にローカルモデルが変更されました

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.installed = ローカルモデルはまだインストールされていません

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.running = ローカルモデルは実行されていません

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.can = ローカルモデルの状態を読み取れません

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.is = ローカルモデルの状態が古くなっています

journal.window.thinking.thinking.brain.reason.the.local.model.stopped.responding = ローカルモデルの応答が止まりました

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the = モデルが確認に応答しませんでした

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the.variant2 = モデルが期待した形式で応答しませんでした

journal.window.thinking.thinking.brain.reason.the.model.isn.t.available.right = モデルは今利用できません

journal.window.thinking.thinking.brain.reason.the.model.wasn.t.found = モデルが見つかりませんでした

journal.window.thinking.thinking.brain.reason.the.provider.s.usage.limit.was = プロバイダーの利用上限に達しました

journal.window.thinking.thinking.brain.reason.the.request.was.turned.down = リクエストが拒否されました

journal.window.thinking.thinking.brain.reason.the.service.didn.t.pass.verification = サービスが検証に通りませんでした

journal.window.thinking.thinking.brain.reason.the.thinking.settings.need.fixing = 思考設定の修正が必要です

journal.window.thinking.thinking.brain.reason.this.chatgpt.account.isn.t.eligible = このChatGPTアカウントは対象外です

journal.window.thinking.thinking.brain.reason.your.endpoint.isn.t.fully.set = エンドポイントのセットアップがまだ終わっていません

journal.window.thinking.thinking.brain.reason.your.journal.needs.to.verify.the = ジャーナルがサービスをもう一度検証する必要があります

journal.window.thinking.thinking.component.status.unknown.unknown = 不明

journal.window.thinking.thinking.response.error.or.detail.a.required.field.is.missing = 必須の入力欄が未入力です。

journal.window.thinking.thinking.response.error.or.detail.attempt.id.is.required = attempt_idが必要です

journal.window.thinking.thinking.response.error.or.detail.byo.local.endpoint.is.active = 自分のローカルエンドポイントがアクティブです

journal.window.thinking.thinking.response.error.or.detail.choose.which.model.to.use.with = 先にキーで使うモデルを選んでください。

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned = コンフィデンシャル処理をオフにできませんでした。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned.variant2 = コンフィデンシャル処理をオンにできませんでした。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.being.turned = コンフィデンシャル処理はすでに有効化の途中です。サービスポータルで操作を終えてください。

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.set.up = コンフィデンシャル処理はすでにセットアップ済みです。

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.not.active = コンフィデンシャル処理はオンになっていません。

journal.window.thinking.thinking.response.error.or.detail.endpoint.url.must.be.an.http = endpoint_urlはホスト名を含むhttpまたはhttpsのURLにしてください

journal.window.thinking.thinking.response.error.or.detail.local.status.can.t.be.changed = 今はローカルの状態を変更できません。もう一度確認してください

journal.window.thinking.thinking.response.error.or.detail.local.status.changed.check.again = ローカルの状態が変わりました。もう一度確認してください

journal.window.thinking.thinking.response.error.or.detail.local.thinking.can.t.start.on = ジャーナルのコンピューターではローカル思考を開始できません。

journal.window.thinking.thinking.response.error.or.detail.model.must.be.a.non.empty = modelは空でない文字列にしてください。

journal.window.thinking.thinking.response.error.or.detail.no.data.provided = データがありません

journal.window.thinking.thinking.response.error.or.detail.one.of.those.values.couldn.t = その値の1つは使えませんでした。

journal.window.thinking.thinking.response.error.or.detail.operation.already.running = 処理はすでに実行中です

journal.window.thinking.thinking.response.error.or.detail.runtime.retry.requires.the.current.recovery = ランタイムの再試行には現在の復旧状態が必要です

journal.window.thinking.thinking.response.error.or.detail.that.request.had.no.data.in = そのリクエストにはデータがありませんでした。

journal.window.thinking.thinking.response.error.or.detail.that.setting.couldn.t.be.saved = 1つの値が無効なため、その設定を保存できませんでした。

journal.window.thinking.thinking.response.error.or.detail.that.url.needs.to.start.with = そのURLはhttp://またはhttps://で始まり、ホスト名を含む必要があります。

journal.window.thinking.thinking.response.error.or.detail.those.settings.couldn.t.be.saved = 現在、ほかの処理が設定を変更しているため保存できません。少し待ってからもう一度お試しください。

journal.window.thinking.thinking.response.error.or.detail.value.must.be.a.string = valueは文字列にしてください

journal.window.thinking.thinking.response.error.or.detail.value.must.not.be.empty = valueは空にできません

journal.window.thinking.thinking.response.error.or.detail.your.change.was.saved.but.your = 変更は保存されましたが、ジャーナルがログの項目を確認できませんでした。ジャーナルの状態を確認してください。

journal.window.thinking.thinking.response.error.or.detail.your.key.couldn.t.be.checked = キーを確認できませんでした。もう一度お試しください。繰り返し発生する場合は、ジャーナルの状態を確認してください。

journal.window.thinking.thinking.response.error.or.detail.your.settings.are.busy.try.again = 設定は処理中です。もう一度お試しください。

journal.window.thinking.tooltip.this.run.left.no.log = この実行はログを残していません

journal.window.thinking.visible.text.active = アクティブ

journal.window.thinking.visible.text.all = すべて

journal.window.thinking.visible.text.all.runs.for.this.day = この日のすべての実行

journal.window.thinking.visible.text.busiest.hour = 最も活動が多かった時間

journal.window.thinking.visible.text.catching.up = 遅れを取り戻しています

journal.window.thinking.visible.text.check.back.soon = しばらくしてからもう一度確認してください。

journal.window.thinking.visible.text.checking = 確認中

journal.window.thinking.visible.text.checking.local.readiness = ローカルの準備状況を確認中

journal.window.thinking.visible.text.couldn.t.load.runs = 実行を読み込めませんでした

journal.window.thinking.visible.text.couldn.t.load.that.output = その出力を読み込めませんでした

journal.window.thinking.visible.text.couldn.t.load.that.run = その実行を読み込めませんでした

journal.window.thinking.visible.text.couldn.t.load.the.current.template = 現在のテンプレートを読み込めませんでした

journal.window.thinking.visible.text.didn.t.finish = 完了しませんでした

journal.window.thinking.visible.text.each.thought.is.one.run.your = 各思考はジャーナルが完了した1回の実行で、完了した時間帯に数えられます。

journal.window.thinking.visible.text.it.needs.supported.hardware = 対応ハードウェアが必要です。

journal.window.thinking.visible.text.loading.current.template = 現在のテンプレートを読み込んでいます…

journal.window.thinking.visible.text.loading.output = 出力を読み込んでいます…

journal.window.thinking.visible.text.loading.run.details = 実行の詳細を読み込んでいます…

journal.window.thinking.visible.text.loading.runs = 実行を読み込んでいます…

journal.window.thinking.visible.text.loading.thinking.settings = 思考設定を読み込んでいます…

journal.window.thinking.visible.text.loading.your.processing.setup = 処理設定を読み込んでいます…

journal.window.thinking.visible.text.minimum.requirements = 最低要件 ↗

journal.window.thinking.visible.text.no.failed.runs.match.this.view = この表示に一致する失敗した実行はありません

journal.window.thinking.visible.text.no.request.text.was.saved.for = この実行に保存されたリクエスト本文はありません。

journal.window.thinking.visible.text.no.runs.in.this.facet.on = この日にこの分野の実行はありません

journal.window.thinking.visible.text.no.runs.of.this.kind.on = この日にこの種類の実行はありません

journal.window.thinking.visible.text.no.runs.on.this.day = この日の実行はありません

journal.window.thinking.visible.text.no.runs.on.this.day.match = 現在の表示に一致するこの日の実行はありません。すべての実行か別の日を試してください。

journal.window.thinking.visible.text.off = オフ

journal.window.thinking.visible.text.older.days = それより前の日

journal.window.thinking.visible.text.one.at.a.time.the.one = 一度に1つだけです。点が付いているものが今アクティブです。

journal.window.thinking.visible.text.pick = 選択

journal.window.thinking.visible.text.reading.your.journal.s.thinking = ジャーナルの思考を読み込んでいます…

journal.window.thinking.visible.text.recent.days = 最近の日

journal.window.thinking.visible.text.run.a.thinking.model.right.in = ジャーナル内で思考モデルを直接実行します。

journal.window.thinking.visible.text.run.log = 実行ログ

journal.window.thinking.visible.text.runs.appear.here.when.processing.takes = 処理が行われると、ここに実行が表示されます。

journal.window.thinking.visible.text.show.all.facets = すべての分野を表示

journal.window.thinking.visible.text.show.all.runs = すべての実行を表示

journal.window.thinking.visible.text.still.working = まだ処理しています…

journal.window.thinking.visible.text.stored.text = 保存されたテキスト

journal.window.thinking.visible.text.thinking.hasn.t.caught.up.with = 思考がまだこれらの日に追いついていません:

journal.window.thinking.visible.text.this.run.doesn.t.have.a = この実行には保存された出力がありません。

journal.window.thinking.visible.text.this.run.is.still.in.progress = この実行はまだ進行中です。

journal.window.thinking.visible.text.this.uses.the.current.template.and = これは現在のテンプレートと設定を使っており、この実行で使われた完全な指示ではありません。プレースホルダーが埋まっていないことがあります。

journal.window.thinking.visible.text.thoughts.per.hour = 1時間あたりの思考回数

journal.window.thinking.visible.text.thoughts.per.hour.couldn.t.be = 1時間あたりの思考回数を読み取れませんでした。

journal.window.thinking.visible.text.try.again = 再試行

journal.window.thinking.visible.text.typical.hour = 通常の1時間

journal.window.thinking.visible.text.use.a.google.ai.studio.key = Google AI Studioのキーを使います。

journal.window.thinking.visible.text.use.an.anthropic.api.key = Anthropic APIキーを使います。

journal.window.thinking.visible.text.use.an.openai.api.key = OpenAI APIキーを使います。

journal.window.thinking.visible.text.you.re.pointed.at.your.own = 自分のエンドポイントが指定されています。同梱モデルを実行するには消去してください

journal.window.thinking.window.explanation.checking.whether.your.journal.s.computer = ジャーナルのコンピューターでローカルモデルを実行できるか確認しています。

journal.window.thinking.window.explanation.choose.another.thinking.option.your.journal = 別の思考のオプションを選んでください。選ぶまで、ジャーナルはすべてを残しています。

journal.window.thinking.window.explanation.choose.or.check.your.model.in = セットアップでモデルを選ぶか確認してください。

journal.window.thinking.window.explanation.choose.where.the.thinking.happens.your = 思考を実行する場所を選んでください。選ぶまで、ジャーナルはすべてを残しています。

journal.window.thinking.window.explanation.couldn.t.check.local.setup = ローカルセットアップを確認できませんでした。

journal.window.thinking.window.explanation.couldn.t.check.local.setup.check = ローカルセットアップを確認できませんでした。しばらくしてからもう一度確認してください。

journal.window.thinking.window.explanation.couldn.t.finish.that.request = そのリクエストを完了できませんでした。

journal.window.thinking.window.explanation.couldn.t.get.local.thinking.ready = ローカル思考を準備できませんでした。

journal.window.thinking.window.explanation.couldn.t.tell.whether.your.journal = ジャーナルのコンピューターでローカルモデルを実行できるか判定できませんでした。

journal.window.thinking.window.explanation.each.day.of.the.last.by = 過去30日間の各日（その日の通常の1時間あたり）

journal.window.thinking.window.explanation.each.hour.of.the.last = 過去24時間の各時間

journal.window.thinking.window.explanation.each.hour.of.the.last.days = 過去7日間の各時間

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing = コンフィデンシャル処理のセットアップを終える

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing.your = コンフィデンシャル処理のセットアップを終えてください。終わるまで、ジャーナルはすべてを残しています。

journal.window.thinking.window.explanation.finish.setting.up.local.thinking = ローカル思考のセットアップを終える

journal.window.thinking.window.explanation.finish.setting.up.local.thinking.your = ローカル思考のセットアップを終えてください。終わるまで、ジャーナルはすべてを残しています。

journal.window.thinking.window.explanation.finish.setting.up.your.own.model = 自分のモデルのセットアップを終える

journal.window.thinking.window.explanation.finish.setting.up.your.own.model.variant2 = 自分のモデルのセットアップを終えてください。終わるまで、ジャーナルはすべてを残しています。

journal.window.thinking.window.explanation.installed.but.it.won.t.start = インストール済みですが、ジャーナルのコンピューターで起動しません。

journal.window.thinking.window.explanation.installed.waiting.for.processing.to.confirm = インストール済みです。処理が準備完了を確認するのを待っています。

journal.window.thinking.window.explanation.local.setup.couldn.t.be.cancelled = ローカルセットアップをキャンセルできませんでした。しばらくしてからもう一度確認してください。

journal.window.thinking.window.explanation.local.setup.didn.t.start.check = ローカルセットアップが開始しませんでした。しばらくしてからもう一度確認してください。

journal.window.thinking.window.explanation.local.setup.is.already.running.check = ローカルセットアップはすでに実行中です。しばらくしてからもう一度確認してください。

journal.window.thinking.window.explanation.local.thinking.couldn.t.be.turned = ローカル思考をオンにできませんでした。しばらくしてからもう一度お試しください。

journal.window.thinking.window.explanation.local.thinking.is.getting.ready.your = ローカル思考を準備しています。準備が整うまで、ジャーナルはすべてを残しています。

journal.window.thinking.window.explanation.local.thinking.isn.t.available.where = ローカル思考は、ジャーナルがある場所では利用できません

journal.window.thinking.window.explanation.local.thinking.isn.t.ready.yet = ローカル思考はまだ準備ができていません。

journal.window.thinking.window.explanation.no.detail.was.recorded.for.this = このステップの詳細は残っていません

journal.window.thinking.window.explanation.not.set.up.on.your.journal = ジャーナルのコンピューターではまだセットアップされていません。

journal.window.thinking.window.explanation.point.at.a.bar.or.select = バーをタップまたはポイントするか、グラフを選んで矢印キーを使ってください。

journal.window.thinking.window.explanation.qwen.b.local = Qwen 3.5 4B（ローカル）

journal.window.thinking.window.explanation.some.run.details.aren.t.available = 一部の実行の詳細は今利用できません。

journal.window.thinking.window.explanation.that.run.isn.t.available = その実行は利用できません。

journal.window.thinking.window.explanation.tool.call.did.not.complete = ツール呼び出しが完了しませんでした

journal.window.thinking.window.explanation.your.journal.s.computer.can.t = ジャーナルのコンピューターでは、ローカル思考を実行できません

journal.window.thinking.window.explanation.your.journal.s.computer.can.t.variant2 = ジャーナルのコンピューターでは、ローカル思考を実行できません。準備ができたら別の方法を選んでください。それまで、ジャーナルはすべてを残しています。

journal.window.thinking.window.explanation.your.model.is.ready.you.can = モデルの準備ができました。セットアップで変更できます。

journal.window.thinking.window.explanation.your.own.endpoint.couldn.t.be = 自分のエンドポイントを消去できませんでした。しばらくしてからもう一度お試しください。

journal.window.thinking.window.state.text.a.saved.key = 保存済みのキー

journal.window.thinking.window.state.text.confidential.processing = コンフィデンシャル処理

journal.window.thinking.window.state.text.continue.in.browser = ブラウザで続ける →

journal.window.thinking.window.state.text.couldn.t.check = 確認できませんでした

journal.window.thinking.window.state.text.did.not.complete = 完了しませんでした

journal.window.thinking.window.state.text.endpoint.cleared = エンドポイントを消去しました

journal.window.thinking.window.state.text.endpoint.saved = エンドポイントを保存しました

journal.window.thinking.window.state.text.entity.detection = エンティティの検出

journal.window.thinking.window.state.text.entity.facts = エンティティの事実

journal.window.thinking.window.state.text.just.now = たった今

journal.window.thinking.window.state.text.not.active = オフ

journal.window.thinking.window.state.text.not.ready = 準備ができていません

journal.window.thinking.window.state.text.not.yet = まだ

journal.window.thinking.window.state.text.possible.names = 名前の候補

journal.window.thinking.window.state.text.run.log = 実行ログ

journal.window.thinking.window.state.text.screen.descriptions = 画面の説明

journal.window.thinking.window.state.text.setup.needed = セットアップが必要

journal.window.thinking.window.state.text.still.running = 実行中

journal.window.thinking.window.state.text.thinking.events = 思考イベント

journal.window.thinking.window.state.text.tool.calls = ツール呼び出し

journal.window.thinking.window.state.text.under = 1%未満

journal.window.thinking.window.state.text.your.endpoint = エンドポイント

journal.window.thinking.runs.all.day = { $day }の実行

journal.window.thinking.runs.find.experiences = 分野内の体験の検出

journal.window.thinking.runs.quoted.task = 「{ $task }」

journal.window.thinking.runs.review.experiences = 重なっている体験の確認

journal.window.thinking.runs.suggest.facts = エンティティの事実の提案

journal.window.speakers.source.system = システムの音声

journal.window.speakers.source.imported = インポート済み
