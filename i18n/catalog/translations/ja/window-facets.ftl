journal.setup.cancel.admission = インストーラーの受け入れ判定は利用できません

journal.setup.cancel.attempt = インストーラーの試行情報は利用できません

journal.setup.cancel.busy = インストーラーがロックを保持したままです

journal.setup.cancel.changed = インストールの試行内容が変わりました

journal.setup.cancel.failed = キャンセルできませんでした

journal.setup.cancel.identity = インストーラーのアイデンティティは利用できません

journal.setup.cancel.owner = インストーラーの所有元は利用できません

journal.setup.cleanup.legacy.log = 古いログ別名の整理に失敗しました: { $error }

journal.setup.cleanup.retired.support = 提供終了したサポートポータル状態の整理に失敗しました: { $error }

journal.setup.recovery.check = 復元の状態を確認

journal.setup.recovery.checking = 復元の状態を確認しています…

journal.setup.recovery.continue = 復元を続ける

journal.setup.recovery.credentials.incomplete = ストレージの認証情報を両方入力してください。

journal.setup.recovery.credentials.update = ストレージの認証情報の更新

journal.setup.recovery.details = 復元の詳細

journal.setup.recovery.key.hide = キーを隠す

journal.setup.recovery.key.label = 復旧キー

journal.setup.recovery.key.required = 復旧キーを入力してください。

journal.setup.recovery.key.show = キーを表示

journal.setup.recovery.region = リージョン（任意）

journal.setup.recovery.restoring = ジャーナルを復元しています...

journal.setup.recovery.result.unread = 復元の結果を読み取れませんでした。復元の状態を確認してください。

journal.setup.recovery.secret.hide = シークレットを隠す

journal.setup.recovery.secret.show = シークレットを表示

journal.setup.recovery.stop = 復元を停止

journal.setup.recovery.stop.unread = 停止の結果を読み取れませんでした。復元の状態を確認してください。

journal.setup.recovery.unavailable = 復元の記録が使えないので、ジャーナルの準備ができていません。ヘルプを確認し、それまではバックアップはそのままにしておいてください。ジャーナルの唯一のコピーがそこにある可能性があります。

journal.setup.recovery.unfinished = 復元がまだ完了していません。続けるには復旧キーを入力してください。

journal.setup.recovery.unfinished.storage = 復元がまだ完了していません。続けるには、復旧キーと2つのストレージ認証情報を入力してください。

journal.window.access.notice.removed.body = もうアクセスできません。

journal.window.access.notice.still.body = 引き続きアクセスできます。

journal.window.atmosphere.account = Atmosphereのサインインをセットアップ

journal.window.atmosphere.account.note = このメールアドレスとパスワードを使ってAtmosphereアカウントにサインインします。ジャーナルは独自のサーバー上でアカウントを保管します。

journal.window.atmosphere.account.open = 自分のサーバーアカウントを開く

journal.window.atmosphere.backup.restore.cta = バックアップから復元

journal.window.atmosphere.backup.restore.desc = 投稿、メディア、スペースを新しいコンピューターに復元するには、暗号化されたサーバーバックアップとジャーナルの復旧キーが必要です（solstone.meでは、同じサーバーアドレスが割り当てられたジャーナルに復元してください）。2つのサーバーが同じアイデンティティを更新しないよう、以前のコピーは停止したままにしてください。

journal.window.atmosphere.backup.restore.title = 新しいコンピューターへの復元

journal.window.atmosphere.backup.snapshot.cta = 暗号化バックアップを保存

journal.window.atmosphere.backup.snapshot.desc = Atmosphereのリポジトリ、メディア、スペース、オンラインサーバーのキーの暗号化されたコピーを、ジャーナルの復旧キーで保護して保存します。ジャーナルのバックアップとは別です。

journal.window.atmosphere.backup.snapshot.pause.note = バックアップの保存中は、コピーの一貫性を保つためAtmosphereの提供を数秒間一時停止し、その後自動で再開します。

journal.window.atmosphere.backup.snapshot.title = 暗号化されたサーバーバックアップ

journal.window.atmosphere.change.handle.cta.apply = @{ $new_handle }に切り替える

journal.window.atmosphere.change.handle.intro = 変わらないID（{ $did }）とサーバーアドレス（https://{ $server_host }）は同じままです。現在のハンドル（@{ $current_handle }）は、新しいハンドルの双方向の検証が終わるまで有効なままです。

journal.window.atmosphere.change.handle.old.managed.to.custom.note = 自分のドメインに切り替えると、@{ $current_handle }のDNSレコードは削除されますが、その名前は変わらないID用に確保されたままです。ほかの人は誰も取得できず、あとから戻すこともできます。

journal.window.atmosphere.change.handle.old.managed.to.managed.note = 別のsolstone.meハンドルに切り替えると、@{ $current_handle }のDNSレコードは削除され、その名前はこの先ずっと使われなくなります。自分も含めて、誰も再び取得できません。

journal.window.atmosphere.change.handle.title = 公開ハンドルの変更

journal.window.atmosphere.checked = 公開アドレス経由で最後に接続できたのは{ $time }です。

journal.window.atmosphere.cleanup = 名前は使われなくなりました。DNSからの削除はまだ進行中です。

journal.window.atmosphere.confirm.ack.endpoint = 証明書ログはこの先ずっと公開されたままになり、ほかの公開リンクも残り続ける可能性があることを理解したうえで、ジャーナルのサーバーアドレス（https://{ $pds_hostname }）と変わらないIDを公開のAtmosphereディレクトリ、DNS、証明書ログに公開することを承認します。

journal.window.atmosphere.confirm.ack.endpoint.default = 証明書ログはこの先ずっと公開されたままになり、ほかの公開リンクも残り続ける可能性があることを理解したうえで、ジャーナルのサーバーアドレス（https://{ $pds_hostname }）、デフォルトのハンドル（@{ $pds_hostname }）、変わらないIDを公開のAtmosphereディレクトリ、DNS、証明書ログに公開することを承認します。

journal.window.atmosphere.confirm.ack.endpoint.default.tunnel = 公開リンクが残り続ける可能性があることを理解したうえで、ジャーナルのサーバーアドレス（https://{ $tunnel_host }）、デフォルトのハンドル（@{ $tunnel_host }）、変わらないIDを公開のAtmosphereディレクトリに公開することを承認します。

journal.window.atmosphere.confirm.ack.endpoint.tunnel = 公開リンクが残り続ける可能性があることを理解したうえで、ジャーナルのサーバーアドレス（https://{ $tunnel_host }）と変わらないIDを公開のAtmosphereディレクトリに公開することを承認します。

journal.window.atmosphere.confirm.ack.handle.custom.create = まず@{ $server_host }で開始し、DNS TXTレコード、変わらないID、サーバーアドレスが双方向で一致したら@{ $handle }に切り替えることを承認します。

journal.window.atmosphere.confirm.ack.handle.custom.migrate = DNS TXTレコード、変わらないID、サーバーアドレスが双方向で一致したら、@{ $handle }を既存の変わらないIDに関連付けることを承認します。

journal.window.atmosphere.confirm.ack.handle.managed = @{ $handle }をsolstone.meのDNSに公開し、変わらないIDに関連付けることを承認します。この名前を手放すと元に戻せず、自分も含めて誰も再び取得できないことを理解しました。

journal.window.atmosphere.confirm.card1.body = ジャーナルは非公開のままで、ローカルに残ります。公開または共有しない限り、通常の記憶はパーソナルデータサーバーに入りません。ジャーナルは復旧キーをsol pbcに決して送信しません。

journal.window.atmosphere.confirm.card1.title = 非公開のまま残るもの

journal.window.atmosphere.confirm.card2.body.custom.create = { $domain }用の正確なTXTレコードをジャーナルが案内できるようにするため、まずジャーナルのサーバーアドレス（https://{ $pds_hostname }）、デフォルトのハンドル（@{ $pds_hostname }）、変わらないIDが公開のAtmosphereディレクトリ、DNS、証明書ログに書き込まれます。証明書ログはこの先ずっと公開されたままになり、ほかの公開記録も、停止、サインイン登録の解除、ほかのサーバーへの移行のあとも残る可能性があります。

journal.window.atmosphere.confirm.card2.body.custom.create.tunnel = { $domain }用の正確なTXTレコードをジャーナルが案内できるようにするため、まずジャーナルのサーバーアドレス（https://{ $tunnel_host }）、デフォルトのハンドル（@{ $tunnel_host }）、変わらないIDが公開のAtmosphereディレクトリに書き込まれます。トンネルのDNSと証明書ログはそれ自体が公開されたままになり、公開のAtmosphere記録も、停止や移行のあとも残る可能性があります。

journal.window.atmosphere.confirm.card2.body.custom.migrate = _atproto TXTレコードで{ $domain }を検証するとともに、ジャーナルのサーバーアドレス（https://{ $pds_hostname }）と既存の変わらないIDへの更新内容が公開のAtmosphereディレクトリ、DNS、証明書ログに書き込まれます。証明書ログはこの先ずっと公開されたままになり、ほかの公開記録も、停止、サインイン登録の解除、ほかのサーバーへの移行のあとも残る可能性があります。

journal.window.atmosphere.confirm.card2.body.custom.migrate.tunnel = _atproto TXTレコードで{ $domain }を検証するとともに、ジャーナルのサーバーアドレス（https://{ $tunnel_host }）と既存の変わらないIDへの更新内容が公開のAtmosphereディレクトリに書き込まれます。トンネルのDNSと証明書ログはそれ自体が公開されたままになり、公開のAtmosphere記録も、停止や移行のあとも残る可能性があります。

journal.window.atmosphere.confirm.card2.body.default = ジャーナルのサーバーアドレス（https://{ $pds_hostname }）、デフォルトのハンドル（@{ $pds_hostname }）、変わらないIDが公開のAtmosphereディレクトリ、DNS、証明書ログに書き込まれます。証明書ログはこの先ずっと公開されたままになり、ほかの公開記録も、停止、サインイン登録の解除、ほかのサーバーへの移行のあとも残る可能性があります。

journal.window.atmosphere.confirm.card2.body.default.tunnel = ジャーナルのサーバーアドレス（https://{ $tunnel_host }）、デフォルトのハンドル（@{ $tunnel_host }）、変わらないIDが公開のAtmosphereディレクトリに書き込まれます。トンネルのDNSと証明書ログはそれ自体が公開されたままになり、公開のAtmosphere記録も、停止や移行のあとも残る可能性があります。

journal.window.atmosphere.confirm.card2.body.managed = ジャーナルのサーバーアドレス（https://{ $pds_hostname }）、変わらないID、選んだハンドル（@{ $handle }）が公開のAtmosphereディレクトリ、DNS、証明書ログに書き込まれます。証明書ログはこの先ずっと公開されたままになり、ほかの公開記録も、停止、名前を手放す操作、サインイン登録の解除、ほかのサーバーへの移行のあとも残る可能性があります。あとから@{ $handle }を手放すと元に戻せず、自分も含めて誰も再び取得できません。

journal.window.atmosphere.confirm.card2.title = 公開され、残り続ける可能性があるもの

journal.window.atmosphere.confirm.card3.body.default.offline = ジャーナルが再びオンラインになるまで、リアルタイムのハンドル検索、新規サインイン、投稿、リアルタイムの取得、一部のプライベートスペースへのアクセスは一時停止します。リレーがすでにコピーした公開投稿は、オフライン中も表示され続ける可能性があります。

journal.window.atmosphere.confirm.card3.body.dns.offline = ハンドルはDNSで引き続き解決できます。ジャーナルが再びオンラインになるまで、新規サインイン、投稿、リアルタイムの取得、一部のプライベートスペースへのアクセスは一時停止します。リレーがすでにコピーした公開投稿は、オフライン中も表示され続ける可能性があります。

journal.window.atmosphere.confirm.card3.title.offline = ジャーナルがオフラインの間

journal.window.atmosphere.confirm.card4.details.p1 = solstone.meでは、sol pbcがリレーのホストとDNSゾーンを運営しています。リレーにはネットワークアドレス、タイミング、通信量、サーバーのホスト名が見えますが、通過する暗号化されたHTTPS通信の中身は読めません。

journal.window.atmosphere.confirm.card4.details.p2 = sol pbcは、生成されたサーバーアドレスへの証明書発行をジャーナルのLet's Encryptアカウントキーに限定するDNSの固定を公開します。solstone.meのDNSゾーンの管理権限があれば、その固定を変更して別の証明書を取得することもできます。また、公開証明書の記録は、証明書の透明性ログにずっと残ります。

journal.window.atmosphere.confirm.card4.details.p3 = 選んだ@name.solstone.meハンドルについて、sol pbcはその名前と変わらないIDを関連付ける公開のDNS TXTレコードを公開します。sol pbcがsolstone.meハンドルを取り消すのは、命名ルールの違反、確認された不正利用、欺瞞行為、権利侵害、または法的手続きの場合のみです。その際は法律で許される限り通知と異議申し立ての機会を設け、別の人に譲渡することはありません。自分のドメインでは、代わりに利用中のDNSプロバイダーでそのTXTレコードを公開または削除します。

journal.window.atmosphere.confirm.card4.details.p4 = パーソナルデータサーバーは、専用のストレージとキーを備えた独立した管理プロセスとしてジャーナル内で動作します。通常のジャーナルの記憶は別々のまま保たれ、サーバーからアクセスできません。プライベートスペースは、それを受け取る参加中のサーバーから読めます。

journal.window.atmosphere.confirm.card4.details.summary = 保護の仕組み

journal.window.atmosphere.confirm.card4.surface.sme = ジャーナルは独自のTLSキーを保持し、ローカルでサーバーを動かします。solstone.meのリレーは、読めない暗号化バイト列をそのまま通過させます。sol pbcには、暗号化された接続があったことが見えます。sol pbcは、サインイン登録、このサーバーアドレス、solstone.meハンドルの結び付けを保管します。

journal.window.atmosphere.confirm.card4.surface.tunnel = sol pbcは経路に入りません。利用中のトンネルがhttps://{ $tunnel_host }宛てのAtmosphere通信をジャーナルに運び、ジャーナルはそのリスナー上でAtmosphereのリクエストのみを処理します。

journal.window.atmosphere.confirm.card4.title.sme = sol pbcに見えるもの

journal.window.atmosphere.confirm.card4.title.tunnel = 自分のトンネル

journal.window.atmosphere.confirm.cta.back = 戻る

journal.window.atmosphere.confirm.cta.create.custom = アカウントを作成してDNSを設定

journal.window.atmosphere.confirm.cta.create.default = ジャーナルにアカウントを作成

journal.window.atmosphere.confirm.cta.create.managed = アカウントを作成して@{ $handle }を公開

journal.window.atmosphere.confirm.cta.migrate = ジャーナルへの移行を開始

journal.window.atmosphere.confirm.lead.create = まだ何も公開されていません。アカウントを作成する前に、ジャーナル内で非公開のまま残るものと公開されるものを確認してください。

journal.window.atmosphere.confirm.lead.migrate = 現在のアカウントはまだ何も変更されていません。ジャーナルへの移行を始める前に、公開されるものを確認してください。

journal.window.atmosphere.confirm.summary.handle = 公開ハンドル

journal.window.atmosphere.confirm.summary.server = ジャーナル内のサーバー

journal.window.atmosphere.confirm.title = 公開前の確認

journal.window.atmosphere.detach.button = サーバーをジャーナルから切り離す

journal.window.atmosphere.detach.confirm.changes = この操作は、https://{ $server_host }のジャーナル内サーバーを今後使わないよう恒久的に終了します。証明書ログはこの先ずっと公開されたままになり、公開されている変わらないIDの履歴が残る可能性があり、公開中のDNSレコードは削除するか手放すまで公開されたままです。

journal.window.atmosphere.detach.confirm.commit = 切り離してサーバーを終了

journal.window.atmosphere.detach.confirm.keep = サーバーを切り離さない

journal.window.atmosphere.detach.confirm.reversibility = この操作はこの場では元に戻せません。あとからこのアイデンティティを再び動かすには、暗号化されたサーバーバックアップをジャーナルの復旧キーで復元してください。切り離しても、サービスポータルでは何も変わりません。

journal.window.atmosphere.detach.confirm.safe = ジャーナルの記憶と保存済みの暗号化バックアップには触れません。停止したサーバーのコピーは、古い更新を送らないよう終了扱いでディスク上に残ります。

journal.window.atmosphere.detach.confirm.title = Atmosphereサーバーを切り離しますか？

journal.window.atmosphere.detach.receipt = ローカルのAtmosphereサーバーを終了して切り離しました。ジャーナルには触れていません。

journal.window.atmosphere.dns.card.intro = { $domain }用にこのレコードを追加してください。既存のウェブサイト、メール、ドメイン証明書には触れません。

journal.window.atmosphere.dns.card.title = DNSプロバイダーでTXTレコードを1個追加

journal.window.atmosphere.dns.conflict = TXTレコードが変わらないIDと一致しません。2個目のレコードや古い値がないか確認してください。

journal.window.atmosphere.dns.cta.verify = DNSレコードを検証

journal.window.atmosphere.dns.status.not.found = { $domain }の_atproto TXTレコードはまだ見つかっていません。DNSの変更には通常数分、長い場合は最大1時間かかります。

journal.window.atmosphere.dns.table.fqdn = 完全な名前

journal.window.atmosphere.dns.table.type = 種類

journal.window.atmosphere.dns.table.value = 値

journal.window.atmosphere.email = メールアドレス

journal.window.atmosphere.entry.back = すべてのオプション

journal.window.atmosphere.entry.existing.cta = 既存のアカウントを使う

journal.window.atmosphere.entry.existing.cue = Blueskyまたは任意のAtmosphereのサーバー

journal.window.atmosphere.entry.existing.desc = すでにBlueskyやほかのAtmosphereアプリを使っている場合は、今のサーバーのままサインインするか、ジャーナルへ移行できます。

journal.window.atmosphere.entry.existing.title = すでにAtmosphereアカウントを持っている

journal.window.atmosphere.entry.new.cta = ジャーナルでセットアップ

journal.window.atmosphere.entry.new.cue = ジャーナルがパーソナルデータサーバーです

journal.window.atmosphere.entry.new.desc = 自分のコンピューター上のジャーナル内に保存される、新しいAtmosphereアイデンティティを作成します。

journal.window.atmosphere.entry.new.title = ジャーナルでAtmosphereアカウントを始める

journal.window.atmosphere.entry.remote.notice = 別のデバイスからジャーナルを表示しています。Atmosphereのセットアップは、ジャーナルがあるコンピューターで開始してください。

journal.window.atmosphere.existing.move.bsky.note = .bsky.socialで終わるハンドルはBluesky側に残るため、セットアップ中にジャーナルのアドレスを使うか、新しいハンドルを選べます。

journal.window.atmosphere.existing.move.cta = 続ける

journal.window.atmosphere.existing.move.desc = 変わらないID、公開投稿、メディア、プライベートスペースをBlueskyやほかのサーバーから、自分のコンピューター上のジャーナルへ移行します。

journal.window.atmosphere.existing.move.reassure = 最終ステップで内容を確認して確定するまで、現在のアカウントは何も変わりません。

journal.window.atmosphere.existing.move.title = ジャーナルへ移行

journal.window.atmosphere.existing.password = Atmosphereのパスワード

journal.window.atmosphere.existing.signin.cta = Atmosphereでサインイン

journal.window.atmosphere.existing.signin.desc = アカウントはBlueskyや現在のサーバーに置いたまま、ジャーナルに接続してスペースや体験を共有できます。

journal.window.atmosphere.existing.signin.note = 現在のサーバーが引き続き管理します。ジャーナル向けに新しく公開されるものはありません。

journal.window.atmosphere.existing.signin.title = 今のサーバーのままサインイン

journal.window.atmosphere.existing.title = アカウントをどうしますか？

journal.window.atmosphere.expired = 確認の有効期限が切れたか、内容が変わりました。詳細をもう一度確認してください。

journal.window.atmosphere.failed = ジャーナルはこの手順を完了できませんでした。もう一度試す前に現在の状態を確認してください。

journal.window.atmosphere.handle.check.cta = 空き状況を確認

journal.window.atmosphere.handle.input.domain.label = ドメインまたはサブドメイン

journal.window.atmosphere.handle.input.sme.label = 希望する名前

journal.window.atmosphere.handle.lead = ハンドルは、ほかの人に見つけてもらう名前であり、Atmosphereアプリ全体でのサインインに使います。変わらないIDを失うことなく、いつでも変更できます。

journal.window.atmosphere.handle.opt.default.desc = 追加の名前は不要です。ジャーナルがオンラインの間応答します。あとからいつでもカスタムハンドルに切り替えると、オフライン中もDNSで解決できるようになります。

journal.window.atmosphere.handle.opt.default.title = @{ $default_handle }をそのまま使う

journal.window.atmosphere.handle.opt.domain.desc = alice.exampleのように、すでに所有しているドメインを使えます。ウェブサイト、メール、ドメイン証明書には触れません。

journal.window.atmosphere.handle.opt.domain.title = 自分のドメインを使う

journal.window.atmosphere.handle.opt.sme.desc = 自分の文字体系で先着順に使えます。ジャーナルがオフラインの間もDNSで解決できます。

journal.window.atmosphere.handle.opt.sme.title = @name.solstone.meを選ぶ

journal.window.atmosphere.handle.review.cta = 確認を依頼

journal.window.atmosphere.handle.state.available = @{ $handle }は使えます。確認ステップで確定するまで、確保も公開もされません。

journal.window.atmosphere.handle.state.invalid = 関連のない文字体系を混ぜずに2～24文字で入力し、数字とハイフン以外の文字を1文字以上含めてください（標準的な日本語や韓国語の組み合わせは使えます）。数字と、文字列の途中にある単独のハイフンは使えますが、絵文字や記号は使えません。

journal.window.atmosphere.handle.state.pending = セットアップを終えられるよう、@{ $handle }は{ $deadline }まで確保されます。

journal.window.atmosphere.handle.state.review = @{ $handle }は公開前に確認が必要です。今すぐ別の名前を選ぶか、確認を依頼してください（確認中は最大48時間確保されます）。

journal.window.atmosphere.handle.state.review.unavailable = @{ $handle }は公開前に確認が必要ですが、現在確認を受け付ける余力がありません。別の名前を選ぶか、デフォルトのハンドルをそのまま使うか、自分のドメインを使ってください。

journal.window.atmosphere.handle.state.unavailable = @{ $handle }は使えません。別の名前を試すか、デフォルトのハンドルをそのまま使うか、自分のドメインを使ってください。

journal.window.atmosphere.handle.title = ハンドルの選択

journal.window.atmosphere.inactive = このサーバーではAtmosphereアカウントが有効になっていません。もう一度始める前に、移行状況を確認してください。

journal.window.atmosphere.invalid.domain = alice.exampleのように、所有しているドメインを入力してください。

journal.window.atmosphere.loading = Atmosphereを確認しています…

journal.window.atmosphere.migrate.in.awaiting.activation = https://{ $server_host }への切り替えには署名済みですが、完了するにはAtmosphereサーバーをオンにする必要があります。以前のサーバーで新しい投稿を公開しないでください。ジャーナルで切り替えを完了してください。

journal.window.atmosphere.migrate.in.complete = 移行が完了しました。変わらないIDは同じままです。BlueskyやほかのAtmosphereアプリでhttps://{ $server_host }にサインインし直し、必要に応じてアプリパスワードやパスキーを設定してください（これらは以前のサーバーから引き継がれません）。

journal.window.atmosphere.migrate.in.cta.activate = 切り替えを完了

journal.window.atmosphere.migrate.in.cta.resume = 転送を再開

journal.window.atmosphere.migrate.in.leg.blobs = メディアをコピーしています（{ $synced }/{ $total }）

journal.window.atmosphere.migrate.in.leg.plc = 署名済みの移行を以前のサーバーに確認しています

journal.window.atmosphere.migrate.in.leg.repo = リポジトリのレコードをコピーしています

journal.window.atmosphere.migrate.in.safe = 最終的な署名付きの切り替えの前は、以前のサーバーは有効なままで、いつでもキャンセルできます。

journal.window.atmosphere.migration.note = サーバー上で続けてください。求められたら招待コードを使ってください。移行を承認する前に、投稿、メディア、スペースがあることを確認してください。

journal.window.atmosphere.migration.open = 移行を続ける

journal.window.atmosphere.mismatch = 表示されている名前をそのまま入力してください。

journal.window.atmosphere.move.guide = 新しいサーバーで転送を始めてください。投稿、メディア、スペースがあることを確認し、変わらないIDが新しいサーバーを指していることを確かめるまで、このサーバーを動かしたままにしてください。

journal.window.atmosphere.move.open = 転送ページを開く

journal.window.atmosphere.move.out.cta = ほかのサーバーへの移行を開始

journal.window.atmosphere.move.out.host.note = 変わらないIDは、転送を受け入れる任意のAtmosphereのサーバーへ移行できます。

journal.window.atmosphere.move.out.safe.note = ジャーナルの記憶には触れません。

journal.window.atmosphere.move.out.title = 別のサーバーへのアイデンティティ移行

journal.window.atmosphere.moved = 変わらないIDは別のサーバーを指しています。続ける前に、そのサーバーのAtmosphereアカウントを確認してください。

journal.window.atmosphere.names = solstone.meの名前を管理

journal.window.atmosphere.names.empty = ここにはカスタムのsolstone.meの名前はありません。

journal.window.atmosphere.overview.endpoint.lapsed.cta = サービスポータルを開く

journal.window.atmosphere.overview.endpoint.lapsed.detail = solstone.meが有効でない間、リアルタイムの接続は一時停止します。サーバーアドレスは確保されたままで、ハンドルのDNSレコードも残ります（接続の一時停止中は、デフォルトのハンドルの検索も一時停止します）。いつでも別のサーバーへアイデンティティを移行できます。接続を再開するにはサービスポータルを開いてください。

journal.window.atmosphere.overview.handle.domain.lost = DNSレコードが一致しません

journal.window.atmosphere.overview.handle.verified = DNSで検証済み

journal.window.atmosphere.overview.handle.verified.cached.detail = 最終検証: { $last_verified_at }。ジャーナルがオフラインの間もDNSで解決できます。

journal.window.atmosphere.overview.handle.verified.default.cached.detail = 最終検証: { $last_verified_at }。デフォルトのハンドルはジャーナルがオンラインの間応答します。あとからいつでもカスタムハンドルに切り替えると、オフライン中もDNSで解決できるようになります。

journal.window.atmosphere.page.lede = Bluesky、プライベートスペース、オープンなAtmosphereアプリ全体で使える、持ち運べる1つのアイデンティティ。ジャーナルがパーソナルデータサーバーなので、投稿とソーシャル上のアイデンティティは他人のクラウドではなく、自分のコンピューター上に置かれます。

journal.window.atmosphere.page.primer.p1.body = Blueskyにサインインしたり、ジャーナルからプライベートスペースを共有したり、1つのハンドルでほかのAtmosphereアプリを使ったりできます。すでにBlueskyを使っているなら、Atmosphereアカウントはすでに持っています。

journal.window.atmosphere.page.primer.p1.title = アプリ全体で1つのアイデンティティ

journal.window.atmosphere.page.primer.p2.body = ソーシャルアカウントを他人のサーバーに置くのではなく、ジャーナルが自分のコンピューター上で保管します。通常のジャーナルの記憶は非公開のままで、公開または共有しない限りパーソナルデータサーバーに入りません。

journal.window.atmosphere.page.primer.p2.title = ジャーナルがアイデンティティを保管

journal.window.atmosphere.page.primer.p3.body = 変わらないIDは自分のものです。望むときはいつでも、アイデンティティとデータをほかの受け入れ可能なAtmosphereのサーバーへ移行できます。

journal.window.atmosphere.page.primer.p3.title = いつでも移行できます

journal.window.atmosphere.page.primer.summary = Atmosphereが初めての方へ: 仕組み

journal.window.atmosphere.page.title = Atmosphere

journal.window.atmosphere.password = 新しいAtmosphereのパスワード

journal.window.atmosphere.pause.backup = 暗号化されたサーバーバックアップを保存する前に、提供を停止してください。完了したら提供を再開してください。

journal.window.atmosphere.port = トンネル用のローカルポート

journal.window.atmosphere.provisional = 新しいハンドルが検証されるまで、Atmosphereアカウントは@{ $default_handle }を使います。

journal.window.atmosphere.reach.lead = ジャーナルはローカルで動作します。ジャーナルがAtmosphere上でパーソナルデータサーバーとして機能するには、アプリから接続できる公開HTTPSアドレスが必要です。

journal.window.atmosphere.reach.sme.cta = solstone.meをセットアップ

journal.window.atmosphere.reach.sme.desc = sol pbcは、Atmosphereアプリがジャーナルに接続できるよう、通過する中身を読めないリレーを運営しています。サービスポータルで一度オンにすれば、ジャーナル全体で使えます。

journal.window.atmosphere.reach.sme.notyet = solstone.meはまだ有効になっていません。サービスポータルでセットアップを完了するか、代わりに自分のトンネルを使ってください。

journal.window.atmosphere.reach.sme.ready.cta = solstone.meで続ける

journal.window.atmosphere.reach.sme.ready.title = ジャーナルでsolstone.meはすでにオンです

journal.window.atmosphere.reach.sme.title = solstone.me

journal.window.atmosphere.reach.sme.waiting.body = サービスポータルでsolstone.meの許可を完了してから、ここに戻ってください。ジャーナルが自動で反映します。

journal.window.atmosphere.reach.sme.waiting.open = サービスポータルで続ける

journal.window.atmosphere.reach.sme.waiting.title = solstone.meの許可待ち

journal.window.atmosphere.reach.title = Atmosphereアプリからジャーナルへの接続方法

journal.window.atmosphere.reach.tunnel.check.cta = 接続できるか確認

journal.window.atmosphere.reach.tunnel.desc = 自分のドメインの安定した公開HTTPSアドレスをジャーナルへ向けます。どちらの場合も、ジャーナルがパーソナルデータサーバーのままです。

journal.window.atmosphere.reach.tunnel.host.label = 公開HTTPSホスト名

journal.window.atmosphere.reach.tunnel.host.placeholder = pds.alice.example

journal.window.atmosphere.reach.tunnel.setup.body = 有効な公開HTTPS証明書を使い、{ $tunnel_host }のポート443を{ $listener }に向けてください。HTTPSを終端する第三者のトンネルやプロキシは、通過するAtmosphere通信を読めるため、{ $listener }へ転送する前に自分が管理するコンピューター上でHTTPSを終端してください。

journal.window.atmosphere.reach.tunnel.setup.summary = トンネルをジャーナルへ向ける方法

journal.window.atmosphere.reach.tunnel.title = 自分のトンネル

journal.window.atmosphere.reach.tunnel.unreachable = https://{ $tunnel_host }はまだジャーナルに接続できていません。トンネルとDNSを確認して、もう一度お試しください。

journal.window.atmosphere.reach.tunnel.wrong.cert = https://{ $tunnel_host }が、{ $tunnel_host }と一致しない証明書を返しました。ルーティングと証明書を確認して、もう一度お試しください。

journal.window.atmosphere.reckey.step.title = Atmosphereアイデンティティの保護

journal.window.atmosphere.recovery.key.cta.backup.settings = 暗号化バックアップを開く

journal.window.atmosphere.refresh = もう一度確認

journal.window.atmosphere.restore.file = ジャーナルのフォルダ内のバックアップファイル名

journal.window.atmosphere.review.reason = この名前が適している理由は何ですか？

journal.window.atmosphere.review.sent = 確認の依頼{ $ticket }を受け取りました。名前は{ $deadline }まで確保されます。

journal.window.atmosphere.running = サーバーはジャーナル内で実行中です。

journal.window.atmosphere.saved = 暗号化されたサーバーバックアップをジャーナル内に{ $file }として保存しました。安全な場所にコピーしてください。

journal.window.atmosphere.signin.appview.note = ジャーナルがオンラインの間、リレーが公開投稿を受け取ります。新しくセルフホストされたサーバーの投稿を表示するかどうか、またいつ表示するかは、サードパーティのアプリの索引が独自に決定します。

journal.window.atmosphere.signin.handle.label = ハンドル

journal.window.atmosphere.signin.section.intro = アプリでホスティングプロバイダーを求められたら、カスタムサーバーを選んで下のジャーナルのサーバーアドレスを入力してください。

journal.window.atmosphere.signin.section.title = BlueskyやAtmosphereアプリへのサインイン

journal.window.atmosphere.signin.sharing.cta = ジャーナルの共有に使う

journal.window.atmosphere.start.button = 提供を開始

journal.window.atmosphere.stop.button = 提供を停止

journal.window.atmosphere.stop.confirm.changes = 開いているAtmosphere接続はすぐに閉じます。提供を再開するまで、サインイン、新しい投稿、リアルタイムのスペース更新、デフォルトのハンドルの検索は一時停止します。停止しても、公開されているアイデンティティの履歴は消去されません。

journal.window.atmosphere.stop.confirm.commit = 提供を停止

journal.window.atmosphere.stop.confirm.keep = 提供を続ける

journal.window.atmosphere.stop.confirm.reversibility = この画面からいつでも再開できます。ジャーナルでオフにしても、サービスポータルでは何も変わりません。

journal.window.atmosphere.stop.confirm.safe = ジャーナルと投稿、メディア、スペースには触れません。停止しても、キー、solstone.meのサーバー確保、ハンドルのDNSレコードは削除されません。

journal.window.atmosphere.stop.confirm.title = Atmosphereの提供を停止しますか？

journal.window.atmosphere.stop.receipt = Atmosphereの提供を停止しました。ジャーナルには触れていません。いつでも再開できます。

journal.window.atmosphere.stopped = サーバーはオフラインです。

journal.window.atmosphere.transfer.code = 転送コードを表示

journal.window.atmosphere.transfer.empty = 待機中の転送コードはありません。新しいサーバーまたは転送ページで取得してから、もう一度確認してください。

journal.window.atmosphere.transfer.warning = 変わらないIDの移行を自分で依頼し、新しいサーバーを確認した場合のみこのコードを入力してください。このコードとAtmosphereアカウントへのアクセスがあれば、誰でもアイデンティティを移行できます。

journal.window.atmosphere.type.handle = 確認のため下の名前を入力してください

journal.window.atmosphere.verify = 公開アクセスを確認

journal.window.atmosphere.verify.key = バックアップ設定で既存のジャーナルの復旧キーを確認してから、ここに戻ってください。バックアップはオフのままでも構いません。

journal.window.atmosphere.wait = 少し時間がかかっています。しばらく待ってから、もう一度確認してください。

journal.window.atmosphere.withdraw.name.button = @{ $handle }を手放す

journal.window.atmosphere.withdraw.name.confirm.changes = sol pbcは@{ $handle }の公開DNS TXTレコードを削除し、その名前を恒久的に使えないようにします。自分も含めて、誰も再び取得できません。Atmosphereディレクトリ、キャッシュ、リレーにある以前の公開記録は残り続ける可能性があります。

journal.window.atmosphere.withdraw.name.confirm.commit = @{ $handle }を手放す

journal.window.atmosphere.withdraw.name.confirm.keep = @{ $handle }を残す

journal.window.atmosphere.withdraw.name.confirm.reversibility = @{ $handle }を手放すと元に戻せません。Atmosphereアプリから引き続き見つけられるよう、アカウントは@{ $default_handle }に戻るか、別のハンドルに切り替えられます。

journal.window.atmosphere.withdraw.name.confirm.safe = ジャーナルの記憶、変わらないID、投稿、メディア、スペースには触れません。名前を手放しても、サービスポータルでは何も変わりません。

journal.window.atmosphere.withdraw.name.confirm.title = @{ $handle }を恒久的に手放しますか？

journal.window.atmosphere.withdraw.name.receipt = @{ $handle }はDNSから削除され、この先ずっと使われなくなりました。サーバー、ジャーナル、サービスポータルの設定は変更されていません。

journal.window.date.months.short.apr = 4月

journal.window.date.months.short.aug = 8月

journal.window.date.months.short.dec = 12月

journal.window.date.months.short.feb = 2月

journal.window.date.months.short.jan = 1月

journal.window.date.months.short.jul = 7月

journal.window.date.months.short.jun = 6月

journal.window.date.months.short.mar = 3月

journal.window.date.months.short.may = 5月

journal.window.date.months.short.nov = 11月

journal.window.date.months.short.oct = 10月

journal.window.date.months.short.sep = 9月

journal.window.date.today = 今日

journal.window.date.tomorrow = 明日

journal.window.date.weekdays.friday = 金曜日

journal.window.date.weekdays.monday = 月曜日

journal.window.date.weekdays.saturday = 土曜日

journal.window.date.weekdays.short.fri = 金

journal.window.date.weekdays.short.mon = 月

journal.window.date.weekdays.short.sat = 土

journal.window.date.weekdays.short.sun = 日

journal.window.date.weekdays.short.thu = 木

journal.window.date.weekdays.short.tue = 火

journal.window.date.weekdays.short.wed = 水

journal.window.date.weekdays.sunday = 日曜日

journal.window.date.weekdays.thursday = 木曜日

journal.window.date.weekdays.tuesday = 火曜日

journal.window.date.weekdays.wednesday = 水曜日

journal.window.date.yesterday = 昨日

journal.window.facets.activities.calendar.scheduled.title = そのときのカレンダーの予定: { $meeting_title }

journal.window.facets.activities.calendar.standalone.title = カレンダーの予定: { $meeting_title }

journal.window.facets.activities.calendar.standalone.untitled = カレンダーの予定

journal.window.facets.activities.copy.action.correct = これは違います

journal.window.facets.activities.copy.action.edit = 編集

journal.window.facets.activities.copy.action.hide = 非表示にする

journal.window.facets.activities.copy.action.separate = 分ける

journal.window.facets.activities.copy.action.separate.yes = 分ける

journal.window.facets.activities.copy.action.unhide = 再表示

journal.window.facets.activities.copy.back = 戻る

journal.window.facets.activities.copy.cancel = キャンセル

journal.window.facets.activities.copy.correct.title = これは違います

journal.window.facets.activities.copy.correct.what = 実際にあったこと

journal.window.facets.activities.copy.correct.who = 話した人

journal.window.facets.activities.copy.corrected.by.you = 自分で修正

journal.window.facets.activities.copy.cue.edited = 自分で編集

journal.window.facets.activities.copy.empty.facet.show.all = すべての分野を表示

journal.window.facets.activities.copy.empty.today.heading = 今日はまだありません

journal.window.facets.activities.copy.evidence.open = 記憶画面で開く ›

journal.window.facets.activities.copy.heading.accounts = 元になったソース

journal.window.facets.activities.copy.heading.description = 説明

journal.window.facets.activities.copy.heading.history = 履歴

journal.window.facets.activities.copy.heading.summary = 要約

journal.window.facets.activities.copy.hidden.outline = 非表示

journal.window.facets.activities.copy.history.remove = 編集を取り消す

journal.window.facets.activities.copy.history.removed = 取り消し済み

journal.window.facets.activities.copy.history.you.hid = 非表示にしました

journal.window.facets.activities.copy.history.you.unhid = 再表示しました

journal.window.facets.activities.copy.home.today.link = 今日のアクティビティをすべて見る →

journal.window.facets.activities.copy.label.description = 説明

journal.window.facets.activities.copy.label.title = タイトル

journal.window.facets.activities.copy.lines.loading = 発言を探しています…

journal.window.facets.activities.copy.lines.only = これらの行のみ

journal.window.facets.activities.copy.lines.others = ほかの発言

journal.window.facets.activities.copy.load.error = アクティビティを読み込めませんでした

journal.window.facets.activities.copy.loading = アクティビティを読み込んでいます…

journal.window.facets.activities.copy.now = 今

journal.window.facets.activities.copy.people.loading = ジャーナル内の人を読み込んでいます…

journal.window.facets.activities.copy.person.search = 人を探す

journal.window.facets.activities.copy.reason.other = 非表示

journal.window.facets.activities.copy.reason.owner = 自分で非表示にしました

journal.window.facets.activities.copy.save = 保存

journal.window.facets.activities.copy.scope.all.option = すべての分野

journal.window.facets.activities.copy.sheet.close = 閉じる

journal.window.facets.activities.copy.show.hidden = 非表示の項目を表示

journal.window.facets.activities.copy.speaker.me = 自分

journal.window.facets.activities.copy.speaker.person = ほかの人

journal.window.facets.activities.copy.state.removed = 削除済み

journal.window.facets.activities.copy.state.removed.by.you = 自分で削除済み

journal.window.facets.activities.copy.stop.showing.hidden = 非表示の項目を隠す

journal.window.facets.activities.copy.unhide = 再表示

journal.window.facets.activities.copy.untimed.heading = 時刻なし

journal.window.facets.activities.copy.updating = 更新しています…

journal.window.facets.activities.edit.scope.helper = ここに入力した内容は、そのまま残ります。保存するとこの日のまとめが更新されます。「これについての自分の説明」も、ほかの分野で重なっているアクティビティに引き継がれ、重なっているアクティビティのまとめの文章も合わせて更新されます。

journal.window.facets.activities.edit.scope.helper.body = ここに入力した内容は、そのまま残ります。

journal.window.facets.activities.empty.facet.day = この日、{ $facet_name }にアクティビティはありません

journal.window.facets.activities.evidence.duration.minutes = { $quantity ->
   *[other] { $count }分
}

journal.window.facets.activities.evidence.segments.mixed = { $quantity ->
   *[other] 複数のソースの区間{ $count }個（{ $time_range }）
}

journal.window.facets.activities.evidence.segments.named = { $quantity ->
   *[other] { $stream_name }の区間{ $count }個（{ $time_range }）
}

journal.window.facets.activities.evidence.segments.unknown = { $quantity ->
   *[other] 不明なソースの区間{ $count }個（{ $time_range }）
}

journal.window.facets.activities.evidence.show.all.count = { $quantity ->
   *[other] 区間{ $count }個をすべて表示
}

journal.window.facets.activities.experiences.open = 体験を開く

journal.window.facets.activities.experiences.part.of = 含まれる体験: { $experience_title }

journal.window.facets.activities.experiences.start = このアクティビティから体験を作成

journal.window.facets.activities.hidden.footer.count = { $quantity ->
   *[other] この日の非表示: { $count }件
}

journal.window.facets.activities.hidden.showing.count = { $quantity ->
   *[other] 非表示を{ $count }件表示中
}

journal.window.facets.activities.hide.failed = 非表示にできませんでした。引き続き表示されています。もう一度お試しください。

journal.window.facets.activities.hide.group.confirm.action = { $count }件すべてを非表示

journal.window.facets.activities.hide.group.confirm.body.multiday = { $others_quantity ->
   *[other] この項目は{ $days }日分にわたるほか{ $others }件と関連付けられています。非表示にすると、{ $total }件すべてが画面や検索に表示されなくなり、新しいエージェントのリクエストにも含まれなくなります。ワークアウトのデータは変更されません。「非表示の項目を表示」はいつでもオンにできます。
}

journal.window.facets.activities.hide.group.confirm.body.sameday = { $others_quantity ->
   *[other] この項目はほか{ $others }件と関連付けられています。非表示にすると、{ $total }件すべてが画面や検索に表示されなくなり、新しいエージェントのリクエストにも含まれなくなります。ワークアウトのデータは変更されません。「非表示の項目を表示」はいつでもオンにできます。
}

journal.window.facets.activities.hide.group.confirm.cancel = 表示したままにする

journal.window.facets.activities.hide.group.confirm.title = { $count }件のワークアウト項目をすべて非表示にしますか？

journal.window.facets.activities.history.changed.fields = { $field_group ->
   *[title] タイトルを変更しました
    [description] 説明を変更しました
    [details] これについての自分の説明を変更しました
    [title-description] タイトルと説明を変更しました
    [title-details] タイトルと、これについての自分の説明を変更しました
    [description-details] 説明と、これについての自分の説明を変更しました
    [title-description-details] タイトル、説明、これについての自分の説明を変更しました
}

journal.window.facets.activities.history.changed.unclassified = 変更しました{ $slot1 }

journal.window.facets.activities.history.corrected.lines = { $quantity ->
   *[other] { $count }行の発言者を修正しました
}

journal.window.facets.activities.history.found.stream = { $stream_name }の区間で見つかりました

journal.window.facets.activities.history.remove.description = 取り消す: { $recorded_change }

journal.window.facets.activities.history.suggested.agent = { $agent }が提案

journal.window.facets.activities.history.undo.receipt = 編集を取り消しました。この日のまとめを更新しています。

journal.window.facets.activities.history.undo.receipt.body = 編集を取り消しました。

journal.window.facets.activities.history.undo.subline = 重なっているアクティビティも元に戻します。

journal.window.facets.activities.journal.now = ジャーナルの現在の内容: { $text }

journal.window.facets.activities.left.words = 入力した内容

journal.window.facets.activities.line.correction.help = この回答はチェックを入れた行に適用され、声には適用されません。ジャーナルに声を教えたり、知っている声を整理したりするには、{ $speakers_start }話者ページ{ $speakers_end }へ進んでください。

journal.window.facets.activities.line.drawer.count = { $quantity ->
   *[other] { $count }行
}

journal.window.facets.activities.line.play.time = { $time }の発言を再生

journal.window.facets.activities.line.question.selected = { $quantity ->
   *[other] チェックを入れた{ $count }行の発言者は誰ですか？
}

journal.window.facets.activities.linked.day = この日を見る

journal.window.facets.activities.linked.missing = この日には、このアクティビティが見つかりませんでした。変更された可能性があります。

journal.window.facets.activities.linked.reason.facet = このアクティビティは、表示中の分野ではなく、「{ $facet }」に入っています

journal.window.facets.activities.linked.reason.muted = このアクティビティは、一時停止中の分野「{ $facet }」に入っています

journal.window.facets.activities.look.empty = このアクティビティについて、ほかに書かれている内容はありません。

journal.window.facets.activities.media.action.move = 移動…

journal.window.facets.activities.media.action.move.label.photo = 移動: 写真（{ $time }）を別のアクティビティへ

journal.window.facets.activities.media.action.move.label.screenshot = 移動: スクリーンショット（{ $time }）を別のアクティビティへ

journal.window.facets.activities.media.action.remove = 外す

journal.window.facets.activities.media.action.remove.label.photo = 外す: 写真（{ $time }）をこのアクティビティから

journal.window.facets.activities.media.action.remove.label.screenshot = 外す: スクリーンショット（{ $time }）をこのアクティビティから

journal.window.facets.activities.media.action.restore = 復元

journal.window.facets.activities.media.action.restore.label.photo = 復元: 写真（{ $time }）をこのアクティビティへ

journal.window.facets.activities.media.action.restore.label.screenshot = 復元: スクリーンショット（{ $time }）をこのアクティビティへ

journal.window.facets.activities.media.action.undo = 元に戻す

journal.window.facets.activities.media.fit = ウィンドウに合わせる

journal.window.facets.activities.media.heading = 画像

journal.window.facets.activities.media.kind.photo = 写真

journal.window.facets.activities.media.kind.screenshot = スクリーンショット

journal.window.facets.activities.media.load.failed = 画像を読み込めませんでした

journal.window.facets.activities.media.move.cancel = ここに残す

journal.window.facets.activities.media.move.current = 現在

journal.window.facets.activities.media.move.empty = 近くにほかに移動先のアクティビティがありません。

journal.window.facets.activities.media.move.error = 画像を移動できませんでした。もう一度お試しください。

journal.window.facets.activities.media.move.filter.empty = その検索に一致するアクティビティはありません。

journal.window.facets.activities.media.move.filter.label = アクティビティを絞り込む

journal.window.facets.activities.media.move.filter.placeholder = タイトル、分野、時刻で検索

journal.window.facets.activities.media.move.group.nearby = 近く

journal.window.facets.activities.media.move.group.other = ほかのアクティビティ

journal.window.facets.activities.media.move.heading.photo = 写真（{ $time }）を別のアクティビティへ移動

journal.window.facets.activities.media.move.heading.screenshot = スクリーンショット（{ $time }）を別のアクティビティへ移動

journal.window.facets.activities.media.move.receipt = 「{ $activity_title }」に移動しました。

journal.window.facets.activities.media.open.image = 原寸で表示

journal.window.facets.activities.media.open.label.photo = 写真を開く（{ $time }）

journal.window.facets.activities.media.open.label.photo.described = 写真を開く（{ $time }）: { $description }

journal.window.facets.activities.media.open.label.screenshot = スクリーンショットを開く（{ $time }）

journal.window.facets.activities.media.open.label.screenshot.described = スクリーンショットを開く（{ $time }）: { $description }

journal.window.facets.activities.media.relation.earlier = 以前の撮影

journal.window.facets.activities.media.relation.justafter = 直後

journal.window.facets.activities.media.relation.justbefore = 直前

journal.window.facets.activities.media.relation.nearby = 前後

journal.window.facets.activities.media.relation.ownerpinned = 自分で追加

journal.window.facets.activities.media.remove.error = 画像を外せませんでした。もう一度お試しください。

journal.window.facets.activities.media.remove.receipt.photo = このアクティビティから外しました。写真はジャーナルに残ります。

journal.window.facets.activities.media.remove.receipt.screenshot = このアクティビティから外しました。スクリーンショットはジャーナルに残ります。

journal.window.facets.activities.media.removed.moved.to = 「{ $activity_title }」に移動済み

journal.window.facets.activities.media.removed.note = 外した画像はジャーナルに残り、復元しない限りここに再び関連付けられることはありません。

journal.window.facets.activities.media.removed.summary = { $quantity ->
   *[other] { $count }枚を外しました
}

journal.window.facets.activities.media.restore.error = 画像を復元できませんでした。もう一度お試しください。

journal.window.facets.activities.media.restore.receipt = このアクティビティに復元しました。

journal.window.facets.activities.media.show.all = { $quantity ->
   *[other] 画像{ $count }枚をすべて表示
}

journal.window.facets.activities.media.show.fewer = 表示を減らす

journal.window.facets.activities.media.time.unknown = 日付なし

journal.window.facets.activities.media.viewer.label.photo = 写真ビューアー

journal.window.facets.activities.media.viewer.label.screenshot = スクリーンショットビューアー

journal.window.facets.activities.months.short.apr = 4月

journal.window.facets.activities.months.short.aug = 8月

journal.window.facets.activities.months.short.dec = 12月

journal.window.facets.activities.months.short.feb = 2月

journal.window.facets.activities.months.short.jan = 1月

journal.window.facets.activities.months.short.jul = 7月

journal.window.facets.activities.months.short.jun = 6月

journal.window.facets.activities.months.short.mar = 3月

journal.window.facets.activities.months.short.may = 5月

journal.window.facets.activities.months.short.nov = 11月

journal.window.facets.activities.months.short.oct = 10月

journal.window.facets.activities.months.short.sep = 9月

journal.window.facets.activities.people.recorded.more = { $quantity ->
   *[other] { $first_person }、{ $second_person }、ほか{ $others }人と一緒
}

journal.window.facets.activities.people.recorded.one = { $person }と一緒

journal.window.facets.activities.people.recorded.two = { $first_person }、{ $second_person }と一緒

journal.window.facets.activities.place.device.then = そのとき{ $device_name }があった場所: { $place }

journal.window.facets.activities.response.detail.disallowed.fields = patchに含められないフィールドがあります: { $field_list }

journal.window.facets.activities.response.detail.previous.answer.unreadable = この編集で置き換えられた以前の回答を読み取れません: { $read_error }

journal.window.facets.activities.response.detail.segment.outside.activity = { $segment_path }はこのアクティビティの区間ではありません

journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right = 現在、アクティビティは処理中のため更新できません。少し待ってからもう一度お試しください。

journal.window.facets.activities.response.error.detail.day.must.not.be.after.today = 日付は今日より後にできません

journal.window.facets.activities.response.error.detail.day.not.found = 日付が見つかりません

journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment = 各行にはstream、segment、source、sentence_idを指定してください

journal.window.facets.activities.response.error.detail.facet.must.not.be.empty = 分野を空にすることはできません

journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm = 月の形式が無効です。{ $slot1 }を指定してください

journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of = linesは行のリストである必要があります

journal.window.facets.activities.response.error.detail.only.a.record.in.a.group = 分けられるのは2件以上のグループ内の項目だけです

journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty = patchは空でないオブジェクトである必要があります

journal.window.facets.activities.response.error.detail.patch.must.not.be.empty = patchを空にすることはできません

journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false = playbackはtrueまたはfalseである必要があります

journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the = 取り消す編集はposition、timestamp、actorで指定します

journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner = 編集の取り消しには所有者の操作が必要です

journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs = 発言者の指定には所有者の操作が必要です

journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner = グループを分けるには所有者の操作が必要です

journal.window.facets.activities.response.error.detail.source.must.be.user = sourceは{ $slot1 }である必要があります

journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person = speakerは{ $slot1 }、{ $slot2 }、または{ $slot3 }です

journal.window.facets.activities.response.error.detail.title.must.not.be.empty = タイトルを空にすることはできません

journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right = 現在、アクティビティは処理中のため更新できません。少し待ってからもう一度お試しください。

journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction = 修正を取り消せるのは自分だけです。

journal.window.facets.activities.response.error.message.only.you.can.say.who.said = これらの行の発言者を指定できるのは自分だけです。

journal.window.facets.activities.response.error.message.only.you.can.separate.a.group = グループを分けられるのは自分だけです。

journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created = すでに存在するため、そのアクティビティは作成できませんでした。

journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the = そのアクティビティはこの分野にありません。

journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be = そのアクティビティの設定は使えませんでした。

journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used = その日は使えませんでした。

journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed = その編集は取り消せませんでした。

journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used = その月は使えませんでした。

journal.window.facets.activities.response.error.message.that.request.didn.t.finish = そのリクエストは完了しませんでした。

journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything = ほかの項目とグループ化されていません。

journal.window.facets.activities.response.error.message.this.record.is.being.moved.you = この項目は移動中です。完了したら編集できます。

journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t = それらの行の発言者を保存できませんでした。

journal.window.facets.activities.scope.selected.facet = { $facet_name }を表示中

journal.window.facets.activities.timeline.item.hidden = { $time_range }、{ $facet_name }、非表示: { $activity_title }

journal.window.facets.activities.timeline.item.hidden.source = { $time_range }、{ $facet_name }、{ $stream_name }、非表示: { $activity_title }

journal.window.facets.activities.timeline.item.visible = { $time_range }、{ $facet_name }: { $activity_title }

journal.window.facets.activities.timeline.item.visible.source = { $time_range }、{ $facet_name }、{ $stream_name }: { $activity_title }

journal.window.facets.activities.tip.body = アクティビティは、録音、画面、メモ、写真から作られる個別の時間帯で、それぞれ1つの分野に属します。1つ以上がより大きなまとまりに属するときは、ジャーナルが体験としてもまとめます。

journal.window.facets.activities.tip.dismiss = わかりました

journal.window.facets.activities.tip.heading = アクティビティとは

journal.window.facets.activities.tip.schematic.activity = 1つのアクティビティ

journal.window.facets.activities.tip.schematic.activity.sub = 1つの分野内のまとまった時間

journal.window.facets.activities.tip.schematic.experience = 体験

journal.window.facets.activities.tip.schematic.experience.sub = 注目すべきときはここにまとめられます

journal.window.facets.activities.tip.schematic.segments = 区間

journal.window.facets.activities.tip.schematic.segments.sub = 録音、画面、写真

journal.window.facets.activities.title.show.all = タイトルをすべて表示

journal.window.facets.activities.title.show.less = 折りたたむ

journal.window.facets.activities.unhide.failed = 再表示できませんでした。非表示のままです。もう一度お試しください。

journal.window.facets.activities.window.explanation.a.line.shows.the.wrong.person = 違う人が表示されている発言

journal.window.facets.activities.window.explanation.activities.appear.here.a.little.while = アクティビティは終了から少し後にここへ表示され、さらに情報が入るにつれて充実していきます。

journal.window.facets.activities.window.explanation.added.with.the.solstone.command = solstoneコマンドで追加

journal.window.facets.activities.window.explanation.as.the.day.goes.on.activities = 時間がたつにつれて、共有した内容から作られたアクティビティがここに表示されます。

journal.window.facets.activities.window.explanation.can.t.be.read.right.now = 今は読み取れません

journal.window.facets.activities.window.explanation.changed.with.the.solstone.command = solstoneコマンドで変更

journal.window.facets.activities.window.explanation.couldn.t.load.the.people.in = ジャーナル内の人を読み込めませんでした。

journal.window.facets.activities.window.explanation.couldn.t.remove.that.try.again = 取り消せませんでした。少し待ってからもう一度お試しください。

journal.window.facets.activities.window.explanation.couldn.t.save.that.try.again = 保存できませんでした。少し待ってからもう一度お試しください。

journal.window.facets.activities.window.explanation.couldn.t.save.your.changes.are = 保存できませんでした。変更はまだ残っているので、もう一度お試しください。

journal.window.facets.activities.window.explanation.found.in.segments.from.an.unknown = 不明なソースの区間で見つかりました

journal.window.facets.activities.window.explanation.found.in.segments.from.more.than = 複数のソースの区間で見つかりました

journal.window.facets.activities.window.explanation.grew.as.more.of.it.came = さらに情報が入るにつれて内容が増えました

journal.window.facets.activities.window.explanation.hidden.it.s.still.in.your = 画面や検索には表示されず、新しいエージェントのリクエストにも含まれません。ジャーナルには残っています。

journal.window.facets.activities.window.explanation.hidden.with.the.solstone.command = solstoneコマンドで非表示

journal.window.facets.activities.window.explanation.it.won.t.join.this.group = このグループには二度と加わりません。何も削除されません。

journal.window.facets.activities.window.explanation.lines.your.journal.credits.to.you = ジャーナルが自分の発言とした行

journal.window.facets.activities.window.explanation.more.than.one.source = 複数のソース

journal.window.facets.activities.window.explanation.no.activities.on.this.day = この日にアクティビティはありません

journal.window.facets.activities.window.explanation.no.longer.in.your.journal = ジャーナルにはもうありません

journal.window.facets.activities.window.explanation.no.one.in.your.journal.matches = ジャーナルに一致する人はいません。

journal.window.facets.activities.window.explanation.on.your.calendar.then = そのときのカレンダーの予定

journal.window.facets.activities.window.explanation.other.facets.have.activities.on.this = この日、ほかの分野にはアクティビティがあります。

journal.window.facets.activities.window.explanation.part.of.it.removed = 一部削除済み

journal.window.facets.activities.window.explanation.pick.an.activity.to.see.what = アクティビティを選ぶと、その元になった内容を確認できます。

journal.window.facets.activities.window.explanation.say.it.the.way.you.d = 友達に話すように書いてください: 誰が何をしたか、何が決まったか、まだ決まっていないことは何か。

journal.window.facets.activities.window.explanation.seen.as.cancelled.or.declined = キャンセルまたは辞退扱い

journal.window.facets.activities.window.explanation.some.of.those.lines.aren.t = それらの行の一部は、このアクティビティには含まれていません。

journal.window.facets.activities.window.explanation.someone.i.don.t.know = 知らない人

journal.window.facets.activities.window.explanation.tell.your.journal.in.your.own = 自分の言葉でジャーナルに伝える

journal.window.facets.activities.window.explanation.that.changed.since.it.was.shown = 表示後に内容が変わりました。現在の状態はこちらです。

journal.window.facets.activities.window.explanation.that.person.can.t.be.chosen = その人は選べません。ほかの人か、知らない人を選んでください。

journal.window.facets.activities.window.explanation.the.journal.adds.activities.as.it = ジャーナルは、共有された内容を処理しながらアクティビティを追加します。

journal.window.facets.activities.window.explanation.these.lines.can.t.take.an = これらの行では発言者を指定できません。代わりに、何があったかをジャーナルに伝えられます。

journal.window.facets.activities.window.explanation.these.lines.have.changed.since.they = これらの行は表示後に変わりました。戻って開き直してください。

journal.window.facets.activities.window.explanation.this.was.a.recording.or.video = 録音または動画の再生

journal.window.facets.activities.window.explanation.tick.the.lines.you.want.to = まず、修正したい行にチェックを入れてください。

journal.window.facets.activities.window.explanation.unhidden.with.the.solstone.command = solstoneコマンドで再表示

journal.window.facets.activities.window.explanation.unhide.the.day.on.the.body = からだのデータ画面でこの日を再表示

journal.window.facets.activities.window.explanation.what.it.s.based.on = 元になった内容

journal.window.facets.activities.window.explanation.who.said.the.lines.you.ticked = チェックを入れた行の発言者は誰ですか？

journal.window.facets.activities.window.explanation.yes.it.was.playing = はい、再生中でした

journal.window.facets.activities.window.explanation.you.hid.this.day.s.body = この日のからだのデータを非表示にしました

journal.window.facets.activities.window.explanation.you.said.this.was.a.recording = 録音または動画の再生中だったと回答しました

journal.window.facets.activities.window.explanation.you.told.your.journal.what.happened = 何があったかをジャーナルに伝えました

journal.window.facets.activities.window.explanation.your.account.of.it = これについての自分の説明

journal.window.facets.activities.window.explanation.your.earlier.answers.about.who.spoke = ここで誰が話したかについての以前の回答を読み取れないため、今回は保存されませんでした。

journal.window.facets.activities.window.explanation.your.journal.doesn.t.know.which = ジャーナルはどの人が自分なのかをまだ知らないため、発言を自分のものとして扱えません。

journal.window.facets.activities.window.explanation.your.journal.will.think.this.through = ジャーナルはこれを、ほかの誰も参加していない、視聴したものとして思考し直します。

journal.window.facets.awareness.response.detail.multiple.import.answers = { $slot1 }のいずれか1つだけを指定してください（指定された値: { $answer_list }）

journal.window.facets.awareness.response.detail.unknown.section = '{ $section_name }'という状況の把握セクションはありません

journal.window.facets.awareness.response.detail.unreadable.settings = { $settings_path }の設定ファイルを読み取れませんでした。設定は変更されていません。ファイルを修復するか、{ $slot3 }をバックアップから復元してから、もう一度お試しください。

journal.window.facets.awareness.response.error.detail.kind.is.required = kindは必須です

journal.window.facets.awareness.response.error.detail.no.request.body = リクエスト本文がありません

journal.window.facets.awareness.response.error.detail.request.body.must.be.a.json = リクエスト本文は{ $slot1 }オブジェクトである必要があります

journal.window.facets.awareness.response.error.message.a.required.field.is.missing = 必須の入力欄が未入力です。

journal.window.facets.awareness.response.error.message.one.of.those.values.couldn.t = その値の1つは使えませんでした。

journal.window.facets.awareness.response.error.message.that.json.request.couldn.t.be = その{ $slot1 }リクエストを読み取れませんでした。

journal.window.facets.awareness.response.error.message.that.part.of.your.journal.couldn = ジャーナルのその部分は見つかりませんでした。

journal.window.facets.awareness.response.error.message.that.request.didn.t.finish = そのリクエストは完了しませんでした。

journal.window.facets.awareness.response.error.message.that.request.had.no.data.in = そのリクエストにはデータがありませんでした。

journal.window.facets.awareness.response.error.message.the.awareness.operation.is.busy = 状況の把握の処理はビジー状態です。

journal.window.facets.awareness.response.error.message.your.settings.couldn.t.be.read = 設定を読み取れませんでした。

journal.window.facets.awareness.response.imports.busy.detail = インポートが処理中です。もう一度お試しください

journal.window.facets.awareness.response.one.import.answer = { $slot1 }のいずれか1つだけを指定してください

journal.window.facets.curation.ambiguity.apply = 保存

journal.window.facets.curation.ambiguity.no = いいえ

journal.window.facets.curation.ambiguity.origins = 登場した場所

journal.window.facets.curation.ambiguity.origins.one = この名前が登場した場所

journal.window.facets.curation.ambiguity.question = 「{ $ambiguous_name }」に一致するのはどれですか？

journal.window.facets.curation.ambiguity.resolved.partial = { $resolved_quantity ->
   *[other] { $candidate_name }として{ $resolved }件の選択を保存しました。{ $remaining_quantity ->
       *[other] このグループにはあと{ $remaining }件残っています。
    }
}

journal.window.facets.curation.ambiguity.resolved.receipt = { $resolved_quantity ->
   *[other] { $candidate_name }として{ $resolved }件の選択を保存しました。
}

journal.window.facets.curation.ambiguity.same = 「{ $ambiguous_name }」は{ $candidate_name }と同じものですか？

journal.window.facets.curation.ambiguity.same.person = 「{ $ambiguous_name }」は{ $candidate_name }と同じ人ですか？

journal.window.facets.curation.ambiguity.unticked = いくつかにチェックを入れると、残りはあとで回答できるようにここに残ります。

journal.window.facets.curation.ambiguity.waiting = { $waiting_quantity ->
   *[other] これらの名前がいちばん近い候補です。次にほか{ $waiting }件が続きます。
}

journal.window.facets.curation.ambiguity.which.names = このうち{ $candidate_name }はどれですか？

journal.window.facets.curation.ambiguity.which.ticked = チェックを入れた名前に一致するのはどれですか？

journal.window.facets.curation.ambiguity.yes = はい

journal.window.facets.curation.answered.choice = 選んだ項目: { $choice }

journal.window.facets.curation.answered.merged = { $name }に統合しました。

journal.window.facets.curation.button.label.try.again = 再試行

journal.window.facets.curation.disclosure.label.source.evidence = 元になった手がかり

journal.window.facets.curation.disclosure.label.technical.details = 技術的な詳細

journal.window.facets.curation.evidence.showing.partial = { $shown_quantity ->
   *[other] { $total_quantity ->
       *[other] { $total }件中{ $shown }件を表示中
    }
}

journal.window.facets.curation.evidence.total.pieces = { $quantity ->
   *[other] 場面{ $count }件
}

journal.window.facets.curation.facet.additional.names = 別の表記: { $alias_list }。

journal.window.facets.curation.facet.create.question = 分野「{ $facet_name }」を作成しますか？

journal.window.facets.curation.facet.create.scope = ジャーナルの一部が今の分野にうまく収まっていません。新しい分野は空で始まり、今後の日から項目が入ります。過去のアクティビティはそのままの場所に残り、あとから設定で作成することもできます。

journal.window.facets.curation.facet.dismissed.receipt = 「{ $facet_name }」を閉じました。再び提案されることはありません。

journal.window.facets.curation.gone = この件は回答済みか、もう提案されていません。

journal.window.facets.curation.gone.typed = ここに入力していた内容: { $text }

journal.window.facets.curation.list.items = { $preceding_items }、{ $last_item }

journal.window.facets.curation.look.person = { $person_name }について

journal.window.facets.curation.pair.combined.receipt = 1つの声にまとめました。

journal.window.facets.curation.pair.confirm.action = 声をまとめる

journal.window.facets.curation.pair.confirm.body = 2つの声のサンプルをこの先ずっと1つの声にまとめます。今のところ、文字起こしや人の項目は変わりません。

journal.window.facets.curation.pair.confirm.cancel = 別々のままにする

journal.window.facets.curation.pair.confirm.title = これら2つの声をまとめますか？

journal.window.facets.curation.pair.listen = 聞く

journal.window.facets.curation.pair.more = ほかの録音と詳細

journal.window.facets.curation.placeholder.this.is.a.speaker.label.not = これは名前ではなく話者ラベルです

journal.window.facets.curation.preview.activities.count = { $quantity ->
   *[other] 変更されるアクティビティの項目: { $count }件
}

journal.window.facets.curation.preview.aliases = 追加される別名: { $aliases }

journal.window.facets.curation.preview.emails.count = { $quantity ->
   *[other] 追加されるメールアドレス: { $count }件
}

journal.window.facets.curation.preview.facet.links = { $moved_quantity ->
   *[other] 分野の関連付け: { $moved }件移動、{ $merged_quantity ->
       *[other] { $merged }件統合
    }
}

journal.window.facets.curation.preview.notes.count = { $quantity ->
   *[other] 統合する名前側のメモ: { $count }件
}

journal.window.facets.curation.preview.observations.count = { $quantity ->
   *[other] 移動するメモ: { $count }件
}

journal.window.facets.curation.preview.speaker.labels.count = { $quantity ->
   *[other] 変更される話者ラベル: { $count }件
}

journal.window.facets.curation.preview.speaker.segments = { $labels_quantity ->
   *[other] 話者ラベルの更新: { $labels }件、{ $corrections_quantity ->
       *[other] 修正{ $corrections }件
    }
}

journal.window.facets.curation.preview.voice.samples = { $added_quantity ->
   *[other] 移動する声のサンプル: { $added }件追加、{ $total_quantity ->
       *[other] 合計{ $total }件
    }
}

journal.window.facets.curation.response.batch.candidate.identity.missing = 候補にfacet、source_slug、またはtarget_slugがありません

journal.window.facets.curation.response.candidate.absent = 候補が見つかりません

journal.window.facets.curation.response.candidate.accept.status = ステータス{ $slot1 }{ $status }の候補は承認できません

journal.window.facets.curation.response.candidate.dismiss.status = ステータス{ $slot1 }{ $status }の候補は閉じられません

journal.window.facets.curation.response.candidate.kept.name.missing = 「{ $name }」は、名前を残さずにすでに「{ $kept }」に統合されています。エンティティページで「{ $kept }」の別名に「{ $name }」を追加してから、もう一度承認してください。

journal.window.facets.curation.response.candidate.preview.status = ステータス{ $slot1 }{ $status }の候補はプレビューできません

journal.window.facets.curation.response.copy.action.failed = 処理できませんでした。もう一度お試しください。

journal.window.facets.curation.response.copy.ambiguity.body = 「{ $slot1 }」に一致するのはどれですか？

journal.window.facets.curation.response.copy.ambiguity.choose.action = { $slot1 }を選択

journal.window.facets.curation.response.copy.ambiguity.dismiss.action = どれでもない

journal.window.facets.curation.response.copy.ambiguity.origin.label = 登場した場所

journal.window.facets.curation.response.copy.empty.state = 今確認する項目はありません。

journal.window.facets.curation.response.copy.entity.batch.confirm.dismiss.action = すべて別々のままにする

journal.window.facets.curation.response.copy.entity.batch.confirm.merge.action = すべて統合

journal.window.facets.curation.response.copy.entity.batch.dismiss.action = 選択したものを別々のままにする

journal.window.facets.curation.response.copy.entity.batch.dismiss.lead = これらの組み合わせは別々のままにします:

journal.window.facets.curation.response.copy.entity.batch.dismiss.summary = { $slot2 }件中{ $slot1 }件を別々のままにしました。

journal.window.facets.curation.response.copy.entity.batch.failed.note = 下にある{ $slot1 }件はまだ確認が必要です。

journal.window.facets.curation.response.copy.entity.batch.merge.action = 選択したものを統合

journal.window.facets.curation.response.copy.entity.batch.merge.lead = これらの組み合わせを統合します。統合は元に戻せません:

journal.window.facets.curation.response.copy.entity.batch.merge.summary = { $slot2 }件中{ $slot1 }件を統合しました。

journal.window.facets.curation.response.copy.entity.body = 「{ $slot1 }」と「{ $slot2 }」は同じエンティティのようです。統合しますか？

journal.window.facets.curation.response.copy.entity.cancel.action = キャンセル

journal.window.facets.curation.response.copy.entity.confirm.action = 統合を確定

journal.window.facets.curation.response.copy.entity.dismiss.action = 別々のままにする

journal.window.facets.curation.response.copy.entity.done.for.now.action = 今はここまで

journal.window.facets.curation.response.copy.entity.facets.label = （{ $slot1 }内）

journal.window.facets.curation.response.copy.entity.group.lede = これら{ $slot1 }件の組み合わせはよく似ています。統合すると名前が整理されます。

journal.window.facets.curation.response.copy.entity.merge.action = 統合

journal.window.facets.curation.response.copy.entity.preview.empty = この統合ではジャーナルの変更は不要です。

journal.window.facets.curation.response.copy.entity.preview.errors = 一部の区間の更新は確認が必要な場合があります。

journal.window.facets.curation.response.copy.entity.preview.lead = 統合する前に、変更内容を確認してください。統合は元に戻せません。

journal.window.facets.curation.response.copy.entity.progress.label = { $slot1 }件確認済み · 残り{ $slot2 }件

journal.window.facets.curation.response.copy.entity.select.all.action = すべてを選択

journal.window.facets.curation.response.copy.entity.show.rest.action = 残りを表示（{ $slot1 }件）

journal.window.facets.curation.response.copy.facet.body = ジャーナルのアクティビティが今の分野にうまく収まっていません。分野「{ $slot1 }」を作成しますか？

journal.window.facets.curation.response.copy.facet.create.action = 分野を作成

journal.window.facets.curation.response.copy.facet.dismiss.action = 今後提案しない

journal.window.facets.curation.response.copy.heading = 候補

journal.window.facets.curation.response.copy.preview.activities = 変更されるアクティビティの項目

journal.window.facets.curation.response.copy.preview.akas.label = 追加される別名

journal.window.facets.curation.response.copy.preview.emails.label = 追加されるメールアドレス

journal.window.facets.curation.response.copy.preview.facets.label = 分野の関連付け

journal.window.facets.curation.response.copy.preview.labels = 変更される話者ラベル

journal.window.facets.curation.response.copy.preview.notes.source = 統合する名前側のメモ

journal.window.facets.curation.response.copy.preview.observations.label = 移動するメモ

journal.window.facets.curation.response.copy.preview.partial = この統合では、分野の関連付けと写真もまとめます。

journal.window.facets.curation.response.copy.preview.segments.label = 更新される話者ラベル

journal.window.facets.curation.response.copy.preview.voiceprints.label = 移動する声のサンプル

journal.window.facets.curation.response.copy.repair.required = { $slot1 } { $slot2 }

journal.window.facets.curation.response.copy.review.restore.action = 確認に戻す

journal.window.facets.curation.response.copy.speaker.body = 「{ $slot1 }」と「{ $slot2 }」は同じ話者の可能性があります。統合しますか？

journal.window.facets.curation.response.copy.speaker.candidate.pair.body = ジャーナル内の2つの声が似ています。まとめますか？

journal.window.facets.curation.response.copy.speaker.candidate.pair.dismiss.action = 別々のままにする

journal.window.facets.curation.response.copy.speaker.candidate.pair.intervals.label = 発話区間

journal.window.facets.curation.response.copy.speaker.candidate.pair.merge.action = 声をまとめる

journal.window.facets.curation.response.copy.speaker.candidate.pair.similarity.label = コサイン

journal.window.facets.curation.response.copy.speaker.candidate.pair.source.label = 声1

journal.window.facets.curation.response.copy.speaker.candidate.pair.target.label = 声2

journal.window.facets.curation.response.copy.speaker.dismiss.action = 別々のままにする

journal.window.facets.curation.response.copy.speaker.merge.action = 統合を確認

journal.window.facets.curation.response.detail.missing.field = { $field_name }がありません

journal.window.facets.curation.response.detail.unknown.group = 不明な整理グループ: { $group }

journal.window.facets.curation.response.detail.unreadable.settings = { $settings_path }の設定ファイルを読み取れませんでした。設定は変更されていません。ファイルを修復するか、{ $slot3 }をバックアップから復元してから、もう一度お試しください。

journal.window.facets.curation.response.entity.busy.detail = エンティティの統合候補が処理中です。もう一度お試しください

journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a = キーが{ $slot1 }と一致しません

journal.window.facets.curation.response.error.detail.key.does.not.match.source.id = キーが{ $slot1 }と一致しません

journal.window.facets.curation.response.error.message.a.required.field.is.missing = 必須の入力欄が未入力です。

journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t = その値の1つは使えませんでした。

journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be = そのエンティティの操作を完了できませんでした。

journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation = そのリストは整理画面でページ送りする対象ではありません。

journal.window.facets.curation.response.error.message.the.entity.operation.is.busy = エンティティの操作はビジー状態です。

journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read = 設定を読み取れませんでした。

journal.window.facets.curation.response.pair.already.confirmed = 確認済みの2つの候補は統合できません

journal.window.facets.curation.response.pair.already.merged = 候補の組み合わせはすでに統合済みです

journal.window.facets.curation.response.pair.anchor.absent = 候補のアンカーが見つかりません

journal.window.facets.curation.response.pair.below.threshold = 候補の組み合わせが確認のしきい値を下回っています

journal.window.facets.curation.response.pair.rejected = 却下された候補は統合できません

journal.window.facets.curation.response.speaker.busy.detail = 話者の候補が処理中です。もう一度お試しください

journal.window.facets.curation.review.lead = ジャーナルの有力な候補から順に表示されます。残りはあと回しにでき、答えなくても問題ありません。

journal.window.facets.curation.set.aside.subtitle = 自動で処理したか、脇に置いたものです。ここに回答待ちはありません。

journal.window.facets.curation.speaker.merge.question = 「{ $source_name }」と「{ $target_name }」は同じ話者の可能性があります。統合しますか？

journal.window.facets.curation.status.text.restore.to.review = 確認に戻す

journal.window.facets.curation.suggestion.display.text.another.change.is.in.progress.try = 別の変更が進行中です。少し待ってからもう一度お試しください。

journal.window.facets.curation.suggestion.display.text.automatic.review = 自動確認

journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh = その選択を適用できませんでした。候補を更新して、もう一度お試しください。

journal.window.facets.curation.suggestion.display.text.couldn.t.save.that.change.try = その変更を保存できませんでした。もう一度お試しください。

journal.window.facets.curation.suggestion.display.text.facet.suggestions = 分野の候補

journal.window.facets.curation.suggestion.display.text.names.to.clarify = 確認が必要な名前

journal.window.facets.curation.suggestion.display.text.possible.duplicate.voices = 重複の可能性がある声

journal.window.facets.curation.suggestion.display.text.show.more = さらに表示

journal.window.facets.curation.suggestion.display.text.this.suggestion.or.one.of.its = この候補またはその一致相手のいずれかはもう利用できません。候補を更新してください。

journal.window.facets.curation.suggestions.accept = 承認

journal.window.facets.curation.suggestions.account.attributed.agent = 自分の説明（{ $agent_name }が記入）

journal.window.facets.curation.suggestions.basis.agent.journal.shows = { $agent_name }はジャーナル内でこれを見つけたとしています

journal.window.facets.curation.suggestions.basis.agent.my.own.work = { $agent_name }はこれを直接知っているとしています

journal.window.facets.curation.suggestions.basis.agent.outside.source = { $agent_name }はジャーナルの外でこれを見つけたとしています

journal.window.facets.curation.suggestions.basis.agent.owner.said = { $agent_name }は所有者から聞いたとしています

journal.window.facets.curation.suggestions.cancel = キャンセル

journal.window.facets.curation.suggestions.dismiss = 無視

journal.window.facets.curation.suggestions.earlier.accepted = 承認済み

journal.window.facets.curation.suggestions.earlier.agent = 以前のエージェント

journal.window.facets.curation.suggestions.earlier.dismissed = 無視しました

journal.window.facets.curation.suggestions.earlier.in.duplicates = 重複候補内にあります

journal.window.facets.curation.suggestions.earlier.not.accepted = 未承認

journal.window.facets.curation.suggestions.earlier.stale = 変更済み

journal.window.facets.curation.suggestions.edit = 編集

journal.window.facets.curation.suggestions.edit.name.label = 名前

journal.window.facets.curation.suggestions.filter.empty.agent = { $agent_name }からの待機中の項目はありません。

journal.window.facets.curation.suggestions.filter.only.agent = { $agent_name }からの項目のみ。

journal.window.facets.curation.suggestions.group = エージェントから

journal.window.facets.curation.suggestions.keep.name = 使用する名前

journal.window.facets.curation.suggestions.kind.name = 名前

journal.window.facets.curation.suggestions.kind.same.person = 同じ人

journal.window.facets.curation.suggestions.kind.what.happened = 実際にあったこと

journal.window.facets.curation.suggestions.kind.who.said.it = 話した人

journal.window.facets.curation.suggestions.lines.assigned.named = { $quantity ->
   *[other] { $count }行の発言者は{ $speaker }です
}

journal.window.facets.curation.suggestions.lines.assigned.owner = { $quantity ->
   *[other] { $count }行の発言者は{ $speaker_start }自分{ $speaker_end }です
}

journal.window.facets.curation.suggestions.lines.assigned.unknown = { $quantity ->
   *[other] { $count }行の発言者は{ $speaker_start }知らない人{ $speaker_end }です
}

journal.window.facets.curation.suggestions.name.alias = { $former_name }（別名: { $new_name }）

journal.window.facets.curation.suggestions.name.change = { $former_name } → { $new_name }

journal.window.facets.curation.suggestions.now = ジャーナルの現在の内容

journal.window.facets.curation.suggestions.now.people = ジャーナルに登録されている人

journal.window.facets.curation.suggestions.ok = OK

journal.window.facets.curation.suggestions.open = 開く

journal.window.facets.curation.suggestions.open.activity = アクティビティを開く

journal.window.facets.curation.suggestions.open.duplicates = 重複候補を開く

journal.window.facets.curation.suggestions.open.lines = 行を開く

journal.window.facets.curation.suggestions.open.person.name = { $person_name }を開く

journal.window.facets.curation.suggestions.person.facet.membership = { $facet_list }内

journal.window.facets.curation.suggestions.person.notes.count = { $quantity ->
   *[other] メモ{ $count }件
}

journal.window.facets.curation.suggestions.person.voice.samples.count = { $quantity ->
   *[other] 声のサンプル{ $count }件
}

journal.window.facets.curation.suggestions.receipt.accepted.alias = { $agent_name }の提案を承認しました。{ $former_name }は{ $new_name }とも呼ばれるようになりました。

journal.window.facets.curation.suggestions.receipt.accepted.ask = { $agent_name }の提案を承認しました。ジャーナルがもう一度思考します。

journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed = { $agent_name }の提案を承認して保存しましたが、ジャーナルがもう一度思考することを確認できませんでした。

journal.window.facets.curation.suggestions.receipt.accepted.merged.people = { $agent_name }の提案を承認しました。{ $merged_name }と{ $kept_name }は1人の人になり、名前は{ $kept_name }になりました。

journal.window.facets.curation.suggestions.receipt.accepted.partial = このアクティビティについて{ $agent_name }の提案を承認しました。ほかのいくつかのアクティビティは更新できませんでした。

journal.window.facets.curation.suggestions.receipt.accepted.rename = { $agent_name }の提案を承認しました。{ $former_name }は{ $new_name }になりました。

journal.window.facets.curation.suggestions.receipt.accepted.simple = { $agent_name }の提案を承認しました。

journal.window.facets.curation.suggestions.receipt.dismissed.agent = 無視しました。{ $agent_name }がこれを再び提案した場合、すでに断ったことが{ $agent_name }に伝えられます。

journal.window.facets.curation.suggestions.receipt.undone.alias = 元に戻しました。{ $new_name }はもう{ $former_name }の別名ではありません。

journal.window.facets.curation.suggestions.receipt.undone.rename = 元に戻しました。{ $new_name }は再び{ $former_name }です。

journal.window.facets.curation.suggestions.retry = 再試行

journal.window.facets.curation.suggestions.same.person.merge.action = 「{ $kept_name }」に統合

journal.window.facets.curation.suggestions.show.all = すべてのエージェントを表示

journal.window.facets.curation.suggestions.show.more = さらに表示

journal.window.facets.curation.suggestions.stale.changed.after.agent = { $agent_name }が提案したあとに内容が変わったため、承認できるものはありません。現在の状態は次のとおりです:

journal.window.facets.curation.suggestions.stale.chip = 変更済み

journal.window.facets.curation.suggestions.stale.pair.changed.after.agent = { $agent_name }が提案したあとに{ $first_name }または{ $second_name }が変わったため、承認できるものはありません。

journal.window.facets.curation.suggestions.stale.pair.journal.candidate = ジャーナルはすでに{ $first_name }と{ $second_name }が同じ人かどうかを質問しています。重複候補で回答できます。

journal.window.facets.curation.suggestions.stale.pair.journal.question = { $first_name }と{ $second_name }についてはジャーナル独自の質問があるため、ここで承認できるものはありません。

journal.window.facets.curation.suggestions.stale.pair.owner.answered = { $first_name }と{ $second_name }はすでに別々のままにしてあるため、承認できるものはありません。

journal.window.facets.curation.suggestions.suggested = 提案内容

journal.window.facets.curation.suggestions.then = 承認すると

journal.window.facets.curation.suggestions.then.account.days = 「これについての自分の説明」をもとに、ジャーナルがこのアクティビティと{ $affected_days }について思考し直します。

journal.window.facets.curation.suggestions.then.activities.days = { $quantity ->
   *[other] { $count }件のアクティビティと、{ $affected_days }についてジャーナルが思考し直します。
}

journal.window.facets.curation.suggestions.then.alias.name = ジャーナルはこの人を{ $new_name }とも呼びます。前のバージョンはバージョン履歴に残り、そこから復元できます。

journal.window.facets.curation.suggestions.then.merge.people = ジャーナルには{ $kept_name }（別名{ $merged_name }）という1人の人が残り、{ $merged_name }に関連付けられたものはすべて{ $kept_name }へ移動します。統合は元に戻せません。

journal.window.facets.curation.suggestions.then.retain.previous.name = これからジャーナルはこの人を{ $new_name }と呼びます。{ $former_name }はバージョン履歴に残り、そこから復元できます。

journal.window.facets.curation.suggestions.undo = 元に戻す

journal.window.facets.curation.suggestions.undone.plain = 元に戻しました。

journal.window.facets.curation.suggestions.updating = 更新しています…

journal.window.facets.curation.suggestions.why = 理由

journal.window.facets.curation.text.loading.suggestions = 候補を読み込んでいます…

journal.window.facets.curation.visible.text.cluster = グループ:

journal.window.facets.curation.visible.text.could.not.load.suggestions = 候補を読み込めませんでした。

journal.window.facets.curation.visible.text.day = 日付:

journal.window.facets.curation.visible.text.loading.suggestions = 候補を読み込んでいます…

journal.window.facets.curation.visible.text.segment = 区間:

journal.window.facets.curation.visible.text.source = ソース:

journal.window.facets.curation.visible.text.stream = ストリーム:

journal.window.facets.curation.window.explanation.a.close.spelling.match.was.chosen = つづりが近いものが自動で選ばれました

journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing = 承認できなかったため、何も変更されていません。少し待ってからもう一度お試しください。

journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents = エージェントの提案を読み込めませんでした。

journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you = その後に自分で変更したため、元に戻せませんでした。自分の変更はそのまま残ります。

journal.window.facets.curation.window.explanation.earlier.from.your.agents = エージェントからの以前の提案

journal.window.facets.curation.window.explanation.merge.them.into.one.person = 1人の人に統合

journal.window.facets.curation.window.explanation.possible.duplicate.speaker.names = 重複の可能性がある話者名

journal.window.facets.curation.window.explanation.saved.for.some.activities = 一部のアクティビティで保存済み

journal.window.facets.curation.window.explanation.that.didn.t.go.through.try = 処理できませんでした。もう一度お試しください。

journal.window.facets.curation.window.explanation.the.names.have.little.in.common = 名前の共通点がほとんどありません

journal.window.facets.curation.window.explanation.the.suggested.entity.is.no.longer = 提案されたエンティティはもう存在しません

journal.window.facets.curation.window.explanation.the.suggested.entity.is.not.a = 提案されたエンティティは人ではありません

journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right = 今は承認できません。

journal.window.facets.curation.window.explanation.this.was.a.recording.or.video = 録音または動画の再生

journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t = 元に戻しましたが、ジャーナルがもう一度思考することを確認できませんでした。

journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about = 元に戻しました。ジャーナルはその変更なしで思考し直します。

journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as = 承認した内容は自分の説明として残ります。

journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it = 承認後、元に戻しました

journal.window.facets.curation.window.explanation.you.kept.them.separate = 別々のままにしました

journal.window.facets.curation.window.explanation.your.account.of.it = これについての自分の説明

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so = ジャーナルから応答がなかったため、すでに処理済みの可能性があります。もう一度試しても二重には実行されません。

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2 = ジャーナルから応答がなかったため、すでに承認済みの可能性があります。もう一度試しても二重には承認されません。

journal.window.facets.curation.window.explanation.your.journal.will.think.this.through = ジャーナルはこれを、ほかの誰も参加していない、視聴したものとして思考し直します。

journal.window.facets.experiences.action.add = 追加

journal.window.facets.experiences.action.back.to.list = 一覧に戻る

journal.window.facets.experiences.action.cancel = キャンセル

journal.window.facets.experiences.action.done = 完了

journal.window.facets.experiences.action.edit = 編集

journal.window.facets.experiences.action.edit.activities = アクティビティを追加・削除

journal.window.facets.experiences.action.hide = 非表示にする

journal.window.facets.experiences.action.load.more = 以前の体験を読み込む

journal.window.facets.experiences.action.new = 新しい体験

journal.window.facets.experiences.action.open.in.activities = アクティビティで開く

journal.window.facets.experiences.action.open.photo = 写真を開く

journal.window.facets.experiences.action.open.transcripts = 記憶画面で開く

journal.window.facets.experiences.action.remove = 外す

journal.window.facets.experiences.action.save.changes = 変更を保存

journal.window.facets.experiences.action.share = 共有

journal.window.facets.experiences.action.show.hidden = 非表示の項目を表示

journal.window.facets.experiences.action.stop.showing.hidden = 非表示の項目を隠す

journal.window.facets.experiences.action.undo = 元に戻す

journal.window.facets.experiences.action.unhide = 再表示

journal.window.facets.experiences.activities.alike = 見分けのつかないアクティビティがあるため、ここでは外せません。その日を開いて内容を確認してください。

journal.window.facets.experiences.activities.cross.helper = ほかの分野の近くのアクティビティを表示します。この体験は引き続き{ $facet_name }に残ります。

journal.window.facets.experiences.activities.cross.toggle = ほかの分野のアクティビティを含める

journal.window.facets.experiences.activities.heading = この体験に含まれるアクティビティ

journal.window.facets.experiences.activities.included = 含まれる項目

journal.window.facets.experiences.activities.nearby.cross = 近くのアクティビティ（すべての分野）

journal.window.facets.experiences.activities.nearby.empty.cross = すべての分野で、ほかに近くのアクティビティはありません。

journal.window.facets.experiences.activities.nearby.empty.facet = { $facet_name }には、ほかに近くのアクティビティはありません。

journal.window.facets.experiences.activities.nearby.facet = 近くのアクティビティ（{ $facet_name }）

journal.window.facets.experiences.activities.remove.note = アクティビティを外すと、ジャーナルが自動で再び追加しなくなります。

journal.window.facets.experiences.detail.not.found = この体験はジャーナルに見つかりませんでした。一覧から別の体験を選べます。

journal.window.facets.experiences.activities.update.error = アクティビティを更新できませんでした。何も変更されていません。

journal.window.facets.experiences.create.day = 日付

journal.window.facets.experiences.create.error = この体験を作成できませんでした。何も変更されていません。

journal.window.facets.experiences.create.facet = 分野

journal.window.facets.experiences.create.fold.summary = { $quantity ->
   *[other] { $source }のアクティビティ{ $count }件（{ $start }～{ $end }）
}

journal.window.facets.experiences.create.heading = 新しい体験

journal.window.facets.experiences.create.no.activities = この日にアクティビティは見つかりませんでした。

journal.window.facets.experiences.create.optional.placeholder = 空欄にするとジャーナルが作成します

journal.window.facets.experiences.create.pick.activities = まとめるアクティビティを選択

journal.window.facets.experiences.create.submit = 体験を作成

journal.window.facets.experiences.create.summary.optional = 要約（任意）

journal.window.facets.experiences.create.title.optional = タイトル（任意）

journal.window.facets.experiences.create.validation.pick = 体験を作成するには、アクティビティを1件以上選んでください。

journal.window.facets.experiences.cue.edited = 自分で編集

journal.window.facets.experiences.cue.hidden = 非表示

journal.window.facets.experiences.cue.shared.by = { $name }から共有

journal.window.facets.experiences.day.show.all = すべての日を表示

journal.window.facets.experiences.detail.placeholder = 体験を選ぶと、場面や元になったアクティビティを読めます。

journal.window.facets.experiences.edit.helper = 編集した項目は、アクティビティがこの体験に残っている限りそのまま保たれます。

journal.window.facets.experiences.edit.save.changed = 編集中にこの体験が変更されたため、編集した内容は保存されませんでした。入力した内容はここに残っています。残しておきたいものをコピーしてから、キャンセルして、もう一度編集してください。

journal.window.facets.experiences.edit.save.error = 変更を保存できませんでした。何も変更されていません。

journal.window.facets.experiences.empty.all.body = 1日の終わりに、ジャーナルが注目すべきエピソードをまとめます。また、アクティビティを自分で体験としてまとめることもできます。

journal.window.facets.experiences.empty.all.heading = 体験はまだありません

journal.window.facets.experiences.empty.day.create = この日のアクティビティから作成

journal.window.facets.experiences.empty.day.heading = この日の体験はありません

journal.window.facets.experiences.empty.day.none.body = この日のアクティビティが届くと、注目すべきエピソードがここに表示されます。

journal.window.facets.experiences.empty.day.none.heading = この日の体験やアクティビティはありません

journal.window.facets.experiences.empty.day.today = 今日の注目すべきエピソードは、1日の終わりに表示されます。体験を自分で作成することもできます。

journal.window.facets.experiences.empty.day.today.heading = 今日の体験はまだありません

journal.window.facets.experiences.empty.day.view.activities = アクティビティを見る

journal.window.facets.experiences.empty.day.with.activities = { $quantity ->
   *[other] { $count }件のアクティビティは、体験にならずにそのまま残っています。ジャーナルが体験にするのは注目すべきエピソードだけですが、自分で作成することもできます。
}

journal.window.facets.experiences.empty.facet.body = ほかの分野には閲覧できる体験があります。

journal.window.facets.experiences.empty.facet.heading = { $facet_name }に体験はありません

journal.window.facets.experiences.empty.facet.show.all = すべての分野を表示

journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group = 相手のアクセスは取り消されました。相手が共有した記憶がグループから外れたか確認できませんでした。完了するにはもう一度外す操作を行ってください。

journal.window.facets.experiences.error.account.cant.make.change.space = このアカウントはこのスペースにその変更を行えません。

journal.window.facets.experiences.error.account.host.returned.different.photo = Atmosphereのアカウントのサーバーで写真を検証できませんでした。

journal.window.facets.experiences.error.account.member.space = 自分のアカウントはこのスペースのメンバーではありません。

journal.window.facets.experiences.error.another.sharing.change.still.progress = 別の共有設定の変更がまだ進行中です。

journal.window.facets.experiences.error.check.experience.being.updated = 体験が更新中かどうか確認できませんでした。

journal.window.facets.experiences.error.choose.between.one.people = 1～100人を選んでください。

journal.window.facets.experiences.error.choose.group.name.characters.or.fewer = グループ名は120文字以下で入力してください。

journal.window.facets.experiences.error.choose.much.experience.share = 体験のうちどれだけ共有するか選んでください。

journal.window.facets.experiences.error.choose.one.person.or.give.group.name = 1人を選ぶか、グループ名を入力してください。

journal.window.facets.experiences.error.choose.someone.other.than.own.account = 自分のアカウント以外の人を選んでください。

journal.window.facets.experiences.error.choose.someone.remove = 外す人を選んでください。

journal.window.facets.experiences.error.confirm.access.space = このスペースに誰がアクセスできるか確認できませんでした。

journal.window.facets.experiences.error.confirm.change.account.host = アカウントのサーバーで変更を確認できませんでした。

journal.window.facets.experiences.error.confirm.photo.reached.account.host = 写真がアカウントのサーバーに届いたか確認できませんでした。

journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here = 共有した記憶が削除されたか確認できませんでした。リンクはまだ残っています。

journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking = スペースが作成されたか確認できませんでした。関連付けを完了するにはもう一度お試しください。

journal.window.facets.experiences.error.experience.changed.being.shared = 共有中に体験が変更されました。

journal.window.facets.experiences.error.experience.no.visible.activities.share = この体験には共有できる表示中のアクティビティがありません。

journal.window.facets.experiences.error.find.account = そのアカウントが見つかりませんでした。

journal.window.facets.experiences.error.find.experience = その体験が見つかりませんでした。

journal.window.facets.experiences.error.find.group.member = そのグループメンバーが見つかりませんでした。

journal.window.facets.experiences.error.find.link = そのリンクが見つかりませんでした。

journal.window.facets.experiences.error.find.shared.memory = その共有の記憶が見つかりませんでした。

journal.window.facets.experiences.error.finish.request = リクエストを完了できませんでした。

journal.window.facets.experiences.error.finish.signing.out = サインアウトを完了できませんでした。

journal.window.facets.experiences.error.forget.sign = サインインの登録を解除できませんでした。

journal.window.facets.experiences.error.group.choose.space = このグループには複数の共有の記憶スペースが掲載されています。使いたいスペースのリンクを使用してください。

journal.window.facets.experiences.error.group.no.listing = このグループには共有の記憶スペースがまだ掲載されていません。

journal.window.facets.experiences.error.group.sign.in = ジャーナルがこのグループの記憶を読める人を確認できるよう、Atmosphereにサインインし直してください。

journal.window.facets.experiences.error.invalid.experience.time = 体験の時刻が無効です。

journal.window.facets.experiences.error.invalid.experience.time.range = 体験の時間範囲が無効です。

journal.window.facets.experiences.error.invite.name.shared.memory.space = この招待には共有の記憶スペースが指定されていません。

journal.window.facets.experiences.error.invite.valid.space.address = この招待には有効なスペースのアドレスがありません。

journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again = この体験内の項目が変わりました。共有シートを開き直してください。

journal.window.facets.experiences.error.link.sharing.access = このリンクには共有のアクセス許可がありません。

journal.window.facets.experiences.error.only.person.started.group.change.members = メンバーを変更できるのは、このグループを作成した人だけです。

journal.window.facets.experiences.error.open.connection = 接続を開けませんでした。

journal.window.facets.experiences.error.open.sharing.settings = 共有設定を開けませんでした。

journal.window.facets.experiences.error.open.sign.callback = サインインを開始できませんでした。もう一度サインインをお試しください。

journal.window.facets.experiences.error.page.shared.memories.no.longer.available = この共有の記憶ページはもう利用できません。

journal.window.facets.experiences.error.photo.available = この写真はこのジャーナルにはありません。

journal.window.facets.experiences.error.prepare.photo.sharing = この写真を共有用に準備できませんでした。

journal.window.facets.experiences.error.read.experience = その体験を読み取れませんでした。

journal.window.facets.experiences.error.read.or.save.sharing.settings = 共有設定の読み取りまたは保存ができませんでした。

journal.window.facets.experiences.error.read.received.memories = 受け取った記憶を読み取れませんでした。

journal.window.facets.experiences.error.read.selected.photo = 選んだ写真を読み取れませんでした。

journal.window.facets.experiences.error.read.share.date = 共有の日付を読み取れませんでした。

journal.window.facets.experiences.error.read.share.settings = 共有設定を読み取れませんでした。

journal.window.facets.experiences.error.read.sign = サインインの登録を読み取れませんでした。

journal.window.facets.experiences.error.received.photo.match.shared.memory = 受け取った写真が共有の記憶と一致しませんでした。

journal.window.facets.experiences.error.remove.received.copy = 受け取ったコピーを削除できませんでした。

journal.window.facets.experiences.error.renew.sign.account.host = アカウントのサーバーでサインインを更新できませんでした。

journal.window.facets.experiences.error.save.received.memory = 受け取った記憶を保存できませんでした。

journal.window.facets.experiences.error.save.received.photo = 受け取った写真を保存できませんでした。
journal.window.facets.experiences.error.share.changed.review = この共有は変更されています。確認するには、共有シートを開き直してください。
journal.window.facets.experiences.error.share.updated.page = ジャーナルがアップデートされました。ページを再読み込みして、共有したいものを選んでください。

journal.window.facets.experiences.error.sign.account.you.used.link = このリンクに使ったアカウントにサインインしてください。

journal.window.facets.experiences.error.sign.atmosphere.account.make.change = この変更を行うにはAtmosphereアカウントにサインインしてください。

journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy = 共有したコピーの削除を完了できるよう、このリンクに使ったAtmosphereアカウントにサインインしてください。

journal.window.facets.experiences.error.space.exists.confirm.access = スペースは存在します。誰がアクセスできるか確認できませんでした。関連付けを完了するには同じ人でやり直してください。

journal.window.facets.experiences.error.space.exists.confirm.group.name = スペースは存在します。グループ名を確認できませんでした。グループのセットアップを完了するには同じ名前と人でやり直してください。

journal.window.facets.experiences.error.space.host.different.access.settings = サーバー上のスペースのアクセス設定が異なっています。

journal.window.facets.experiences.error.space.publish.access.settings = このスペースはアクセス設定を公開していません。

journal.window.facets.experiences.error.start.sign = サインインを開始できませんでした。

journal.window.facets.experiences.error.start.sign.account.host = そのアカウントのサーバーでサインインを開始できませんでした。

journal.window.facets.experiences.error.verify.account = そのアカウントを検証できませんでした。

journal.window.facets.experiences.error.verify.member.space = このスペースのメンバーを検証できませんでした。

journal.window.facets.experiences.error.verify.person.started.space = このスペースを作成した人を検証できませんでした。

journal.window.facets.experiences.error.verify.read.space = このスペースを読める人を確認できませんでした。

journal.window.facets.experiences.error.verify.senders.account.name = 送信元のアカウント名を検証できませんでした。

journal.window.facets.experiences.error.verify.shared.memory = この記憶を誰が共有したか検証できませんでした。

journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed = ジャーナルは削除を確認できませんでした。もう一度試します。

journal.window.facets.experiences.field.moments = 場面

journal.window.facets.experiences.field.summary = 要約

journal.window.facets.experiences.field.time = 時刻

journal.window.facets.experiences.field.time.end = 終了時刻

journal.window.facets.experiences.field.title = タイトル

journal.window.facets.experiences.field.what.happened = 起きたこと

journal.window.facets.experiences.group.add = Atmosphereのハンドルで人を追加

journal.window.facets.experiences.group.name = グループ名

journal.window.facets.experiences.group.name.help = グループの全員にこの名前が表示されます。

journal.window.facets.experiences.group.roster.note = グループの全員がほかのメンバーを確認でき、ここで自分の体験を共有できます。

journal.window.facets.experiences.group.submit = グループを開始

journal.window.facets.experiences.group.title = グループを開始

journal.window.facets.experiences.heading = 体験

journal.window.facets.experiences.heading.moments = 場面

journal.window.facets.experiences.hidden.footer.count = { $quantity ->
   *[other] 非表示{ $count }件
}

journal.window.facets.experiences.hidden.showing.count = { $quantity ->
   *[other] 非表示を{ $count }件表示中
}

journal.window.facets.experiences.hide.activities.link = { $quantity ->
   *[other] アクティビティを見る
}

journal.window.facets.experiences.hide.activities.none = この体験は非表示です。

journal.window.facets.experiences.hide.activities.shown = { $quantity ->
   *[other] この体験は非表示です。含まれるアクティビティ{ $count }件は引き続き検索と接続済みのエージェントに表示されます。同じように非表示にできます。
}

journal.window.facets.experiences.hide.error = この体験を非表示にできませんでした。何も変更されていません。

journal.window.facets.experiences.hold.kept = 入力したまま保持

journal.window.facets.experiences.hold.release = ジャーナルに書き直させる

journal.window.facets.experiences.hold.release.confirm.action.moment = 保存済みの場面を書き直す

journal.window.facets.experiences.hold.release.confirm.action.summary = 保存済みの要約を書き直す

journal.window.facets.experiences.hold.release.confirm.action.title = 保存済みのタイトルを書き直す

journal.window.facets.experiences.hold.release.confirm.body.moment = 保存した場面の文面を、ジャーナルが新しく生成した内容に置き換えます。この書き直しは元に戻せません。

journal.window.facets.experiences.hold.release.confirm.body.summary = 保存した要約の文面を、ジャーナルが新しく生成した要約に置き換えます。この書き直しは元に戻せません。

journal.window.facets.experiences.hold.release.confirm.body.title = 保存したタイトルを、ジャーナルが新しく生成したタイトルに置き換えます。この書き直しは元に戻せません。

journal.window.facets.experiences.hold.release.confirm.cancel = 自分の文面を残す

journal.window.facets.experiences.hold.release.confirm.title.moment = この場面をジャーナルに書き直させますか？

journal.window.facets.experiences.hold.release.confirm.title.summary = この要約をジャーナルに書き直させますか？

journal.window.facets.experiences.hold.release.confirm.title.title = このタイトルをジャーナルに書き直させますか？

journal.window.facets.experiences.hold.release.receipt.moment = 新しい場面の作成を順番待ちにしました。バックグラウンドで更新されます。

journal.window.facets.experiences.hold.release.receipt.summary = 新しい要約の作成を順番待ちにしました。バックグラウンドで更新されます。

journal.window.facets.experiences.hold.release.receipt.title = 新しいタイトルの作成を順番待ちにしました。バックグラウンドで更新されます。

journal.window.facets.experiences.invite.back = { $title }の共有に戻る

journal.window.facets.experiences.invite.body = 普段使っている方法で送ってください。相手のジャーナル、または共有の記憶を読めるアプリで開きます。

journal.window.facets.experiences.invite.copy = リンクをコピー

journal.window.facets.experiences.invite.heading = { $name }にこのリンクを送信

journal.window.facets.experiences.invite.more = ほかの開き方

journal.window.facets.experiences.invite.more.body = これはスペース自体のアドレスです。共有の記憶を読めるどのジャーナルやアプリからでも開けます。

journal.window.facets.experiences.invite.privacy = このリンクはsolstone.app上のページを開きますが、スペースを指定する部分は相手のブラウザ内にとどまるため、sol pbcがその情報を知ることはありません。

journal.window.facets.experiences.join.action = 参加

journal.window.facets.experiences.join.body = { $name }が共有した内容は「共有された体験」に表示されます。参加しても自分の体験が共有されることはありません。

journal.window.facets.experiences.join.body.someone = 相手が共有した内容は「共有された体験」に表示されます。参加しても自分の体験が共有されることはありません。

journal.window.facets.experiences.join.done = 参加しました。{ $name }が共有した内容は「共有された体験」に表示されます。

journal.window.facets.experiences.join.from = この招待は{ $account }からです。

journal.window.facets.experiences.join.later = 今はしない

journal.window.facets.experiences.join.open = 「共有された体験」を開く

journal.window.facets.experiences.join.paste.help = 届いた内容を貼り付けてください: { $invite_prefix }で始まる招待リンク、{ $space_prefix }で始まるスペースのアドレス、またはグループのハンドルかDID。

journal.window.facets.experiences.join.paste.invalid = 招待リンク、スペースのアドレス、グループのハンドル、DIDのいずれでもありません。届いた内容を確認してください。

journal.window.facets.experiences.join.paste.label = 招待リンク、スペースのアドレス、またはグループのハンドル

journal.window.facets.experiences.join.paste.open = 招待を開く

journal.window.facets.experiences.join.shareback = ここでも、好きなときに{ $name }と自分の体験を共有できます。

journal.window.facets.experiences.join.signin = 参加するには、まずAtmosphereアカウントでサインインしてください。

journal.window.facets.experiences.join.title = { $name }が体験の共有を希望しています

journal.window.facets.experiences.join.title.someone = 誰かが体験の共有を希望しています

journal.window.facets.experiences.join.who = このスペースのメンバー

journal.window.facets.experiences.link.close.group = このグループを閉じる

journal.window.facets.experiences.link.close.group.body = 自分が共有したものはすべてグループから外れ、今後は誰も追加できなくなります。相手がすでに持っているコピーはそのまま残ります。

journal.window.facets.experiences.link.handle = 相手のAtmosphereハンドル

journal.window.facets.experiences.link.handle.help = 相手に聞いてください。ウェブアドレスのような形式です。

journal.window.facets.experiences.link.handle.placeholder = 例: rosaline.verona.example

journal.window.facets.experiences.link.leave.group = このグループから退出

journal.window.facets.experiences.link.leave.group.body = 自分の体験はグループから外れ、相手の体験も届かなくなります。相手がすでに持っているコピーはそのまま残ります。

journal.window.facets.experiences.link.notfound = { $handle }が見つかりませんでした。相手に表記を確認してください。

journal.window.facets.experiences.link.shareback = 相手もここで体験を共有できるようにする

journal.window.facets.experiences.link.shareback.help = 相手のジャーナルやアプリからこのスペースに追加できるようになり、相手が共有した内容が表示されます。

journal.window.facets.experiences.link.shared.list = ここで共有したもの

journal.window.facets.experiences.link.shared.none = まだありません。

journal.window.facets.experiences.link.title = 人を関連付ける

journal.window.facets.experiences.link.unlink = { $name }との関連付けを外す

journal.window.facets.experiences.link.unlink.body = { $name }と共有したものはすべてスペースから外れます。相手がすでに持っているコピーはそのまま残ります。

journal.window.facets.experiences.load.error = 体験を読み込めませんでした。再読み込みしてお試しください。

journal.window.facets.experiences.loading = 体験を読み込んでいます...

journal.window.facets.experiences.loading.more = 以前の体験を読み込んでいます...

journal.window.facets.experiences.media.photo.alt = この場面の写真

journal.window.facets.experiences.member.add = 人を追加

journal.window.facets.experiences.member.add.help = 追加した人は、ここにすでに共有されている内容をすべて閲覧できます。

journal.window.facets.experiences.member.can.see = 閲覧可能

journal.window.facets.experiences.member.can.share = 閲覧と共有が可能

journal.window.facets.experiences.member.heading = このスペースのメンバー

journal.window.facets.experiences.member.remove = 外す

journal.window.facets.experiences.member.remove.body = 相手にはこのグループから新しい体験や更新された体験が届かなくなります。すでに持っている内容はそのまま残ります。

journal.window.facets.experiences.member.remove.title = { $name }を{ $group }から外しますか？

journal.window.facets.experiences.member.you = 自分

journal.window.facets.experiences.meta.moments.count = { $quantity ->
   *[other] 場面{ $count }件
}

journal.window.facets.experiences.meta.photos.count = { $quantity ->
   *[other] 写真{ $count }枚
}

journal.window.facets.experiences.meta.about = 話題: { $names }

journal.window.facets.experiences.meta.with = { $people }と一緒

journal.window.facets.experiences.moment.add = 場面を追加

journal.window.facets.experiences.moment.from = 元になったアクティビティ: { $activity }

journal.window.facets.experiences.moment.move.down = 場面を後ろへ移動

journal.window.facets.experiences.moment.move.up = 場面を前へ移動

journal.window.facets.experiences.moment.photo.attach = 添付

journal.window.facets.experiences.moment.photo.attached = 添付済み

journal.window.facets.experiences.moment.photos.empty = この体験のアクティビティに添付された写真はありません。

journal.window.facets.experiences.moment.photos.label = この場面の写真

journal.window.facets.experiences.moment.remove = 場面を外す

journal.window.facets.experiences.people.account = Atmosphereアカウント

journal.window.facets.experiences.people.account.none = 共有にはAtmosphereアカウントを使います。ここからサインインすると、ジャーナルがそのサインイン登録を保管します。

journal.window.facets.experiences.people.account.renew = 共有を続けるには、{ $date }までにサインインし直してください。

journal.window.facets.experiences.people.account.signed = { $handle }でサインイン中

journal.window.facets.experiences.people.account.signin = Atmosphereでサインイン

journal.window.facets.experiences.people.account.signout = サインアウト

journal.window.facets.experiences.people.detail.placeholder = 人またはグループを選ぶと、共有している内容を確認できます。

journal.window.facets.experiences.people.empty.detail = 誰かと関連付けたりグループを開始したりすると、共有している内容がここに表示されます。

journal.window.facets.experiences.people.empty.groups = グループはまだありません。

journal.window.facets.experiences.people.empty.people = まだ誰とも関連付けていません。

journal.window.facets.experiences.people.groups = グループ

journal.window.facets.experiences.people.join.invite = 招待から参加

journal.window.facets.experiences.people.link.person = 人を関連付ける

journal.window.facets.experiences.people.people = 人

journal.window.facets.experiences.people.row.counts.both = { $sent_quantity ->
   *[other] 共有{ $sent }件 · { $got_quantity ->
       *[other] 相手から{ $got }件
    }
}

journal.window.facets.experiences.people.row.counts.members = { $people_quantity ->
   *[other] { $people }人 · { $sent_quantity ->
       *[other] 共有{ $sent }件
    }
}

journal.window.facets.experiences.people.row.invited = { $date }に招待

journal.window.facets.experiences.people.signin.required = 人を関連付けたりグループを開始したりするには、上のボタンでAtmosphereにサインインしてください。

journal.window.facets.experiences.people.start.group = グループを開始

journal.window.facets.experiences.people.unbuilt = 人とグループの機能はこのビルドにはまだ入っていません。

journal.window.facets.experiences.preview.made.from = 元になった内容

journal.window.facets.experiences.preview.parts = { $quantity ->
   *[other] 区間{ $count }個
}

journal.window.facets.experiences.preview.with = { $names }と一緒

journal.window.facets.experiences.prov.parts.hide = { $quantity ->
   *[other] 区間を非表示
}

journal.window.facets.experiences.prov.parts.show = { $quantity ->
   *[other] 区間{ $count }個を表示
}

journal.window.facets.experiences.provenance.helper = アクティビティを開いて詳細を表示するか、文字起こしの区間へ進めます。

journal.window.facets.experiences.provenance.summary = { $quantity ->
   *[other] アクティビティ{ $count }件に基づく
}

journal.window.facets.experiences.receipt.copied = リンクをコピーしました。

journal.window.facets.experiences.receipt.linked = { $name }と関連付けました。共有した内容を見つけられるよう、相手にリンクを送ってください。

journal.window.facets.experiences.receipt.photos.omitted = { $count ->
   *[other] 選んだ写真のうち{ $count }枚を除いて{ $name }と共有しました。
}

journal.window.facets.experiences.receipt.saved = 保存しました。{ $name }に新しいバージョンが届きます。

journal.window.facets.experiences.receipt.shared = { $name }と共有しました。この体験が変わると、相手のコピーも更新されます。

journal.window.facets.experiences.receipt.unshared = { $name }との共有を解除しました。

journal.window.facets.experiences.received.empty.body = 関連付けた人が体験を共有すると、誰が共有したかの表示付きでここに現れます。

journal.window.facets.experiences.received.empty.heading = 共有された体験はまだありません

journal.window.facets.experiences.received.footer = { $name }が共有しました。相手が変更すると更新されます。

journal.window.facets.experiences.received.from.group = { $group }内

journal.window.facets.experiences.received.lost = { $name }のスペースにもう参加していません。すでに受け取っていた内容はここに残っています。

journal.window.facets.experiences.received.made.from.help = { $name }は、いつ起きたかを共有しました。内容は共有していません。

journal.window.facets.experiences.received.no.reshare = 共有された体験を、ジャーナルから再共有することはできません。

journal.window.facets.experiences.received.private = 自分の体験には混ざりません。

journal.window.facets.experiences.received.unbuilt = 共有された体験はこのビルドにはまだ入っていません。

journal.window.facets.experiences.review.activities = { $quantity ->
   *[other] アクティビティ{ $count }件
}

journal.window.facets.experiences.review.headings = { $quantity ->
   *[other] アクティビティの見出し{ $count }件
}

journal.window.facets.experiences.review.summary = 要約

journal.window.facets.experiences.review.title = タイトル

journal.window.facets.experiences.scope.activities = { $quantity ->
   *[other] 時刻付きのアクティビティの見出し{ $count }件
}

journal.window.facets.experiences.scope.all = すべての分野

journal.window.facets.experiences.scope.facet = { $facet_name }を表示中

journal.window.facets.experiences.scope.moments = { $quantity ->
   *[other] 場面{ $count }件
}

journal.window.facets.experiences.scope.people = { $quantity ->
   *[other] { $count }人
}

journal.window.facets.experiences.scope.photos = { $quantity ->
   *[other] 写真{ $count }枚
}

journal.window.facets.experiences.scope.places = { $quantity ->
   *[other] 場所{ $count }か所
}

journal.window.facets.experiences.shared.action.another = ほかの人と共有

journal.window.facets.experiences.shared.action.change = 変更

journal.window.facets.experiences.shared.action.review = 確認

journal.window.facets.experiences.shared.action.unshare = 共有を解除

journal.window.facets.experiences.shared.heading = 共有先

journal.window.facets.experiences.shared.left.out = { $quantity ->
   *[other] { $count }件を除外
}

journal.window.facets.experiences.shared.state.ok = 最新の状態です

journal.window.facets.experiences.shared.state.review = 確認待ち

journal.window.facets.experiences.shared.state.review.body = この体験の一部が確認待ちです: { $parts }。確認するまで、その部分から{ $name }に送られるものはありません。

journal.window.facets.experiences.shared.state.review.body.more = この体験の一部が確認待ちです: { $parts }。確認するまで、その部分からこれ以上{ $name }に送られるものはありません。

journal.window.facets.experiences.shared.state.review.deleted = この体験の一部は、削除されたものが元になっている可能性があります: { $parts }。ジャーナルは現在、{ $name }に届く内容からその部分を除外しています。削除されたものを使わずにジャーナルが体験を書き直すまで、またはその部分を確認するまで、除外は続きます。

journal.window.facets.experiences.shared.state.review.deleted.unsent = この体験の一部は、削除されたものが元になっている可能性があります: { $parts }。ジャーナルが再び送信できるようになるまで、{ $name }が持っているコピーには、その部分が引き続き含まれている可能性があります。

journal.window.facets.experiences.shared.state.review.sent = 以前のバージョンのジャーナルが、この内容の一部をすでに{ $name }に送っている可能性があります。

journal.window.facets.experiences.shared.state.signin = もう一度サインイン

journal.window.facets.experiences.shared.state.signin.body = 共有を完了するには、このリンクに使ったAtmosphereアカウントにサインインしてください。

journal.window.facets.experiences.shared.state.updating = 更新中

journal.window.facets.experiences.shared.state.updating.body = ジャーナルがこの体験の一部を書き直しています。終わると{ $name }に新しいバージョンが届きます。

journal.window.facets.experiences.shared.state.waiting = 送信待ち

journal.window.facets.experiences.shared.state.waiting.body = 選択内容は保存されました。ジャーナルがもう一度試します。

journal.window.facets.experiences.shared.tier.full = 概要、場面、写真、アクティビティ

journal.window.facets.experiences.shared.tier.moments = 概要、場面、写真

journal.window.facets.experiences.shared.tier.overview = 概要のみ

journal.window.facets.experiences.sheet.act.goes = { $name }に送られるもの

journal.window.facets.experiences.sheet.act.goes.heading = 見出し「{ $title }」

journal.window.facets.experiences.sheet.act.goes.parts = { $quantity ->
   *[other] { $count }個の区間それぞれの開始時刻と終了時刻
}

journal.window.facets.experiences.sheet.act.goes.times = 行われた時間: { $time }

journal.window.facets.experiences.sheet.act.hide = 送られる内容を隠す

journal.window.facets.experiences.sheet.act.show = 送られる内容を表示

journal.window.facets.experiences.sheet.act.stays = ジャーナルに残るもの

journal.window.facets.experiences.sheet.action.retry = 再試行

journal.window.facets.experiences.sheet.changed.meanwhile = 人を関連付けている間に、この体験が変更されました。新しく追加されたものと書き換えられたものは、最初はチェックが外れています。タイトルと要約は常に送られるため、もう一度読んでください。

journal.window.facets.experiences.sheet.custody = ジャーナルからAtmosphereアカウントへ送られ、アクセスを許可した人向けのスペースに入ります。sol pbcが見ることは決してありません。

journal.window.facets.experiences.sheet.custody.hosts = スペースはエンドツーエンドで暗号化されていません。Atmosphereアカウントのサーバーを運営する人や、共有相手のサーバーを運営する人は、投稿と同じようにそこに保存された内容を読めます。

journal.window.facets.experiences.sheet.custody.more = 仕組み

journal.window.facets.experiences.sheet.custody.signed = ジャーナル自身が、サインインした本人として項目を書き込みます。途中でsol pbcを経由するものはありません。

journal.window.facets.experiences.sheet.custody.unshare = 共有を解除すると、項目はスペースから外れ、相手のアプリは次回確認時にその項目を取り除きます。すでに相手が持っているコピーは残る場合があります。

journal.window.facets.experiences.sheet.edit.words = 文面を変えたい場合は、{ $edit_start }体験を編集{ $edit_end }してください。変更は共有先の全員に届きます。

journal.window.facets.experiences.sheet.error.send = 変更がAtmosphereアカウントに届いたか確認できませんでした。選択内容は残っています。もう一度お試しください。

journal.window.facets.experiences.sheet.group.activities = アクティビティ

journal.window.facets.experiences.sheet.group.members = { $quantity ->
   *[other] { $count }人
}

journal.window.facets.experiences.sheet.group.moments = 場面

journal.window.facets.experiences.sheet.group.about = 話題

journal.window.facets.experiences.sheet.group.people = 人

journal.window.facets.experiences.sheet.group.photos = 写真

journal.window.facets.experiences.sheet.group.places = 場所

journal.window.facets.experiences.sheet.named = { $first }の名前は、まだ{ $where }に含まれています。

journal.window.facets.experiences.sheet.named.fix.activity = アクティビティに名前を出さないようにするには、そのアクティビティを外してください。

journal.window.facets.experiences.sheet.named.fix.photo = 写真の説明に名前を出さないようにするには、その写真を外してください。

journal.window.facets.experiences.sheet.named.fix.words = 文面を変えるには、体験を編集してください。

journal.window.facets.experiences.sheet.pane.choose = 選択

journal.window.facets.experiences.sheet.pane.preview = プレビュー

journal.window.facets.experiences.sheet.photo.help = 写真は位置情報やカメラの詳細なしで送られます。

journal.window.facets.experiences.sheet.photo.text = 各写真は、その横に表示されている説明と一緒に送られます。あとからジャーナルがその説明を変更した場合は、ここで再び保存するまでは、その写真は説明なしで送られます。

journal.window.facets.experiences.sheet.place.help = 地図上の地点としてではなく、名前として送られます。

journal.window.facets.experiences.sheet.preview = { $name }に表示される内容

journal.window.facets.experiences.sheet.preview.help = これは{ $name }に送られる内容です。さらに下の項目には、フルネーム、正確な時刻、自分のタイムゾーンなどの詳細も含まれます。見た目は相手のアプリによって決まります。

journal.window.facets.experiences.sheet.preview.none = 相手に表示される内容

journal.window.facets.experiences.sheet.preview.record = 項目そのものを見る

journal.window.facets.experiences.sheet.review.heading = 確認待ち

journal.window.facets.experiences.sheet.review.headings = アクティビティの見出しは、保存すると{ $name }に送られます。先に変更するには、アクティビティのタイトルを編集してください。送らないようにするには、そのアクティビティを外してください。

journal.window.facets.experiences.sheet.review.help = { $name }と共有するものを選んでください。チェックしないものは共有されません。

journal.window.facets.experiences.sheet.review.words = この文面は、保存すると{ $name }に送られます。先に変更するには、体験を編集してください。

journal.window.facets.experiences.sheet.deleted.heading = 削除されたものが元になっている可能性があるもの

journal.window.facets.experiences.sheet.deleted.why = この体験の元になったものの中に、削除されたものがあります。

journal.window.facets.experiences.sheet.deleted.title = 保存すると、タイトルは常に{ $name }に送られます。このタイトルを送らないようにするには、先に体験のタイトルを編集するか、保存せずに閉じてください。

journal.window.facets.experiences.sheet.scope.deleted = タイトルは、削除されたものが元になっている可能性があります。

journal.window.facets.experiences.sheet.scope = { $name }に送られるもの: タイトル、要約、日時、さらに{ $parts }。

journal.window.facets.experiences.sheet.scope.left = { $quantity ->
   *[other] { $count }件を除外しました。
}

journal.window.facets.experiences.sheet.scope.only = { $name }に送られるもの: タイトル、要約、日時。

journal.window.facets.experiences.sheet.signin.action = Atmosphereでサインイン

journal.window.facets.experiences.sheet.signin.body = 体験を共有するには、Blueskyまたは互換性のあるAtmosphereアカウントでサインインしてください。ジャーナルが直接サインインし、サインイン登録を保管します。

journal.window.facets.experiences.sheet.signin.heading = 共有するためにサインイン

journal.window.facets.experiences.sheet.submit = { $name }と共有

journal.window.facets.experiences.sheet.submit.none = 共有

journal.window.facets.experiences.sheet.submit.update = { $name }用に保存

journal.window.facets.experiences.sheet.them = 相手

journal.window.facets.experiences.sheet.tier = 共有する範囲

journal.window.facets.experiences.sheet.tier.full = 概要、場面、写真、アクティビティ

journal.window.facets.experiences.sheet.tier.full.help.times = 元になったアクティビティ（各見出しと、アクティビティおよび各区間の開始・終了時刻）を追加します。内容そのものはジャーナルに残ります。

journal.window.facets.experiences.sheet.tier.moments = 概要、場面、写真

journal.window.facets.experiences.sheet.tier.moments.help = 各場面と、その場面に選んだ写真を追加します。

journal.window.facets.experiences.sheet.tier.overview = 概要のみ

journal.window.facets.experiences.sheet.tier.overview.help = タイトル、要約、日時、さらに残した人と場所が含まれます。

journal.window.facets.experiences.sheet.title = この体験を共有

journal.window.facets.experiences.sheet.validation.pick = 最初に共有相手を選んでください。

journal.window.facets.experiences.sheet.whats.in = 含まれる内容

journal.window.facets.experiences.sheet.whats.in.help = 外したものは、この体験が更新されても外れたままになります。

journal.window.facets.experiences.sheet.with = 共有相手

journal.window.facets.experiences.sheet.with.already = 共有済み

journal.window.facets.experiences.sheet.with.empty = まだ誰とも関連付けていません。人を関連付けるかグループを開始すると、ここで共有できます。

journal.window.facets.experiences.sheet.with.link = 人を関連付ける

journal.window.facets.experiences.sheet.with.unbuilt = 人やグループの関連付けはこのビルドにはまだ入っていません。送る内容を選んでプレビューすることはできます。

journal.window.facets.experiences.signin.failed = サインインを完了できませんでした。もう一度試すか、ハンドルやサーバーを確認してください。

journal.window.facets.experiences.signin.open = サインインページをもう一度開く

journal.window.facets.experiences.signin.paste.body = ブラウザが別のコンピューターにある場合は、サインイン後に表示されたアドレスを（ページが開かなくても）コピーして、ここに貼り付けてください。

journal.window.facets.experiences.signin.paste.label = 戻された先のアドレス

journal.window.facets.experiences.signin.paste.more = ブラウザが別のコンピューターにありますか？

journal.window.facets.experiences.signin.paste.submit = サインインを完了

journal.window.facets.experiences.signin.waiting = 開いたページでサインインを完了してください。終わると、この画面は自動で進みます。

journal.window.facets.experiences.signin.where.help = 任意です。空欄のままにすると{ $default_host }でサインインします。または、ハンドルか個人サーバーのアドレスを入力してください。

journal.window.facets.experiences.signin.where.label = ハンドルまたはサーバー

journal.window.facets.experiences.social.error = Atmosphereアカウントに接続できませんでした。少し待ってからもう一度お試しください。

journal.window.facets.experiences.source.unknown = 不明なソース

journal.window.facets.experiences.story.none = ここにはまとめの文章がありません。

journal.window.facets.experiences.story.waiting = ジャーナルはまだこのまとめの文章を書いていません。

journal.window.facets.experiences.tab.people = 人とグループ

journal.window.facets.experiences.tab.received = 共有された体験

journal.window.facets.experiences.tab.yours = 自分の体験

journal.window.facets.experiences.tip.body = 体験は、注目すべき会話、外出、ひと続きの作業などから、1件以上のアクティビティをまとめたものです。それ以外のアクティビティは体験にならずに残り、自分で体験にまとめることもできます。

journal.window.facets.experiences.tip.dismiss = わかりました

journal.window.facets.experiences.tip.heading = 体験とは

journal.window.facets.experiences.tip.schematic.activities = アクティビティ（1つの分野内の個別の時間帯）

journal.window.facets.experiences.tip.schematic.ex1 = 17:40 · 買い物

journal.window.facets.experiences.tip.schematic.ex2 = 19:15 · 夕食の会話

journal.window.facets.experiences.tip.schematic.ex3 = 19:20 · 食卓の写真

journal.window.facets.experiences.tip.schematic.exp.meta = 場面2件 · 写真1枚

journal.window.facets.experiences.tip.schematic.exp.title = 近所の人との夕食

journal.window.facets.experiences.tip.schematic.experience = 体験

journal.window.facets.experiences.unhide.error = この体験を再表示できませんでした。何も変更されていません。

journal.window.facets.experiences.unshare.body = スペースから外れ、相手のアプリは次回確認時にその項目を取り除きます。相手がすでに持っているコピーは残る場合があります。

journal.window.facets.experiences.unshare.confirm = 共有を解除

journal.window.facets.experiences.unshare.keep = 共有を続ける

journal.window.facets.experiences.unshare.title = { $name }との共有を解除しますか？

journal.window.facets.experiences.updating.create = 選んだアクティビティから下書きを作成しています。

journal.window.facets.experiences.updating.plain = アクティビティからこの体験を更新しています。

journal.window.facets.experiences.updating.with.holds = 未編集の部分をアクティビティから更新しています。編集した内容は、元のアクティビティが残っている限り保たれます。

journal.window.facets.experiences.where.activity = アクティビティ

journal.window.facets.experiences.where.moment = 場面

journal.window.facets.experiences.where.photo = 写真の説明

journal.window.facets.experiences.where.summary = 要約

journal.window.facets.experiences.where.title = タイトル

journal.window.link.absent = ジャーナルにはありません。

journal.window.link.back = ← 戻る

journal.window.link.heading = このソースは開けません

journal.window.link.invalid = ジャーナルはこのリンクをたどりません。

journal.window.link.open.journal = ジャーナルを開く

journal.window.link.read.error = ジャーナルはこのソースを確認できませんでした。

journal.window.link.try.again = 再試行

journal.window.link.unsupported = ジャーナルはこの種類のソースを表示できません。

journal.window.link.wrong.journal.detail = 別のジャーナル用か、リンクが変更された可能性があります。

journal.window.link.wrong.journal.heading = このリンクはここでは開けません。

journal.window.notes.transcript.edited = 編集済み

journal.window.notes.transcript.removed = もう保管庫（Vault）にはありません

journal.window.notes.transcript.removed.folder = もうフォルダにはありません

journal.window.notes.transcript.removed.words = { $quantity ->
   *[other] { $count }語を削除しました。
}

journal.window.notes.transcript.renamed = { $path }から名前を変更

journal.window.notes.transcript.source = ソース: { $path }

journal.window.shared.api.authentication.required = 認証が必要です

journal.window.shared.api.malformed.response = サーバーの応答の形式が正しくありません

journal.window.shared.api.request.failed = うまくいきませんでした。少し待ってからもう一度お試しください。

journal.window.shared.api.request.failed.http = リクエストに失敗しました（HTTP{ $slot1 }{ $http_status }）

journal.window.shared.api.window.explanation.couldn.t.finish.that.request = そのリクエストを完了できませんでした。

journal.window.shared.app.disclosure.label.show.details = 詳細を表示

journal.window.shared.app.label.disable = オフにする

journal.window.shared.app.label.try.now = 今すぐ試す

journal.window.shared.app.notice.background.task = バックグラウンドタスク:{ $slot1 }{ $app_name }

journal.window.shared.app.notification.segments = 区間:{ $slot1 }{ $count }個

journal.window.shared.app.notification.title = 通知

journal.window.shared.app.request.failed = うまくいきませんでした。少し待ってからもう一度お試しください。

journal.window.shared.app.timeout.stalled = 応答が始まりましたが、その後{ $seconds }秒間何も届きませんでした。

journal.window.shared.app.timeout.waiting = { $seconds }秒以内に応答が返ってきませんでした。

journal.window.shared.app.visible.text.click.to.copy = （クリックでコピー）

journal.window.shared.app.visible.text.copied = （コピーしました）

journal.window.shared.app.visible.text.reason.code = 理由コード:

journal.window.shared.app.visible.text.reference = 参照番号:

journal.window.shared.app.visible.text.server.reason = サーバーの理由:

journal.window.shared.app.visible.text.still.working = まだ処理しています…

journal.window.shared.app.visible.text.time = 時刻:

journal.window.shared.app.window.explanation.also.remove.it.from.your.backups = バックアップからも削除

journal.window.shared.app.window.explanation.also.remove.them.from.your.backups = バックアップからも削除

journal.window.shared.app.window.explanation.backup.is.paused.so.this.happens = バックアップは一時停止中です。再開すると実行されます。

journal.window.shared.app.window.explanation.checking.the.trash.for.originals = ゴミ箱内の元のファイルを確認しています…

journal.window.shared.app.window.explanation.couldn.t.check.the.trash.for = ゴミ箱内の元のファイルを確認できなかったため、まだ消去できません。

journal.window.shared.app.window.explanation.couldn.t.load.this.section = このセクションを読み込めませんでした

journal.window.shared.app.window.explanation.couldn.t.reach.your.journal.some = ジャーナルに接続できませんでした。一部のバックグラウンド更新が一時停止しています。

journal.window.shared.app.window.explanation.reload.to.try.again = 再読み込みして、もう一度お試しください。

journal.window.shared.app.window.explanation.removal.from.your.backups.also.includes = バックアップからの削除には、ゴミ箱に入る前の破損した元のファイルのコピーも含まれます。その中に、最後の正常なコピーが含まれている可能性があります。

journal.window.shared.app.window.explanation.removing.it.from.your.backups.next = 続けて、バックアップから削除します。

journal.window.shared.app.window.explanation.removing.it.from.your.backups.once = バックアップを再開したらバックアップから削除します。

journal.window.shared.app.window.explanation.removing.them.from.your.backups.next = 続けて、バックアップから削除します。

journal.window.shared.app.window.explanation.removing.them.from.your.backups.once = バックアップを再開したらバックアップから削除します。

journal.window.shared.app.window.explanation.the.damaged.originals.stay.in.the.trash = 破損した元のファイルは、消去日までゴミ箱に残ります。その区間が消去されると、復元できなくなります。

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a = その場合、バックアップからジャーナルを復元しても戻せなくなります。バックアップと、その中のほかのデータはそのまま残ります。

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a.variant2 = その場合、バックアップからジャーナルを復元しても戻せなくなります。バックアップと、その中のほかのデータはそのまま残ります。

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your = 今バックアップを確認できなかったため、バックアップはそのままにします。バックアップからも削除するには、あとで消去してください。

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your.many = 今バックアップを確認できなかったため、バックアップはそのままにします。バックアップからも削除するには、あとで消去してください。

journal.window.shared.change.not.saved = 反映されませんでした。ジャーナルに接続できたら、もう一度操作してください。

journal.window.shared.change.page.over = 反映されませんでした。このページではもう保存できません。残しておきたい内容をコピーしてから、ページを開き直してください。

journal.window.shared.console.link.message.count = { $quantity ->
   *[other] システムメッセージ（{ $count }）
}

journal.window.shared.console.link.unread.count = { $quantity ->
   *[other] システムメッセージ（未読{ $count }件）
}

journal.window.shared.console.snapshot.message.count = { $quantity ->
   *[other] システムメッセージ{ $count }件のスナップショット
}

journal.window.shared.date.format.day.time = { $day }{ $slot1 }{ $time }

journal.window.shared.date.format.duration.hour.and.minute.count = { $quantity ->
   *[other] { $hours }時間{ $minutes_quantity ->
       *[other] { $minutes }分
    }
}

journal.window.shared.date.format.duration.hour.count = { $quantity ->
   *[other] { $hours }時間
}

journal.window.shared.date.format.duration.minute.and.second.count = { $quantity ->
   *[other] { $minutes }分{ $seconds_quantity ->
       *[other] { $seconds }秒
    }
}

journal.window.shared.date.format.duration.minute.count = { $quantity ->
   *[other] { $minutes }分
}

journal.window.shared.date.format.duration.second.count = { $quantity ->
   *[other] { $seconds }秒
}

journal.window.shared.date.format.duration.unavailable = 所要時間不明

journal.window.shared.date.format.import.audio = 音声

journal.window.shared.date.format.import.document = 書類

journal.window.shared.date.format.import.ics = カレンダー

journal.window.shared.date.format.import.image = 画像

journal.window.shared.date.format.import.journal.archive = 別のジャーナル

journal.window.shared.date.format.import.obsidian = メモ

journal.window.shared.date.format.imported.source.label = { $source_name }{ $slot1 }· インポート済み

journal.window.shared.date.format.lane.byo = 自分のモデル

journal.window.shared.date.format.lane.default = 処理

journal.window.shared.date.format.lane.local = ローカルでの思考

journal.window.shared.date.format.lane.spp = コンフィデンシャル処理

journal.window.shared.date.format.months.since.apr = 4月

journal.window.shared.date.format.months.since.aug = 8月

journal.window.shared.date.format.months.since.dec = 12月

journal.window.shared.date.format.months.since.feb = 2月

journal.window.shared.date.format.months.since.jan = 1月

journal.window.shared.date.format.months.since.jul = 7月

journal.window.shared.date.format.months.since.jun = 6月

journal.window.shared.date.format.months.since.mar = 3月

journal.window.shared.date.format.months.since.may = 5月

journal.window.shared.date.format.months.since.nov = 11月

journal.window.shared.date.format.months.since.oct = 10月

journal.window.shared.date.format.months.since.sep = 9月

journal.window.shared.date.format.source.agent = エージェント

journal.window.shared.date.format.source.browser = ブラウザ

journal.window.shared.date.format.source.computer = コンピューター

journal.window.shared.date.format.source.device = デバイス

journal.window.shared.date.format.source.ipad = ipad

journal.window.shared.date.format.source.iphone = iphone

journal.window.shared.date.format.source.mac = mac

journal.window.shared.date.format.source.named = { $source }（{ $name }）

journal.window.shared.date.format.source.obsidian.notes = Obsidianのメモ

journal.window.shared.date.format.source.phone = スマートフォン

journal.window.shared.date.format.source.tablet = タブレット

journal.window.shared.date.format.source.terminal = ターミナル

journal.window.shared.date.format.source.unknown = ソース不明

journal.window.shared.date.format.source.watch = スマートウォッチ

journal.window.shared.date.format.source.with.kind = { $source } · { $kind }

journal.window.shared.date.format.time.unavailable = 時刻不明

journal.window.shared.date.nav.accessible.name.change.date.level = 日付の表示単位を変更

journal.window.shared.date.nav.accessible.name.go.to.today = 今日へ移動

journal.window.shared.date.nav.accessible.name.next = 次へ

journal.window.shared.date.nav.accessible.name.next.day = 次の日

journal.window.shared.date.nav.accessible.name.previous = 前へ

journal.window.shared.date.nav.accessible.name.previous.day = 前の日

journal.window.shared.date.nav.cell.date.and.count = { $day_label }、{ $quantity_label }

journal.window.shared.date.nav.cell.selected = { $day_label }、選択中

journal.window.shared.date.nav.days.counting = 日数を数えています…

journal.window.shared.date.nav.days.loading = 日付を読み込んでいます…

journal.window.shared.date.nav.index.failed.day.count = { $quantity ->
   *[other] { $count }日分を数えられませんでした。引き続き試しています。
}

journal.window.shared.date.nav.months.label.april = 4月

journal.window.shared.date.nav.months.label.august = 8月

journal.window.shared.date.nav.months.label.december = 12月

journal.window.shared.date.nav.months.label.february = 2月

journal.window.shared.date.nav.months.label.january = 1月

journal.window.shared.date.nav.months.label.july = 7月

journal.window.shared.date.nav.months.label.june = 6月

journal.window.shared.date.nav.months.label.march = 3月

journal.window.shared.date.nav.months.label.may = 5月

journal.window.shared.date.nav.months.label.november = 11月

journal.window.shared.date.nav.months.label.october = 10月

journal.window.shared.date.nav.months.label.september = 9月

journal.window.shared.date.nav.months.loading = 月を読み込んでいます…

journal.window.shared.date.nav.visible.text.pick.a.day = 日付を選択

journal.window.shared.date.nav.visible.text.today = 今日

journal.window.shared.date.nav.visible.text.try.again = 再試行

journal.window.shared.date.nav.week.current = 今週

journal.window.shared.date.nav.week.headline.month.day = { $slot1 }{ $slot2 }{ $month }{ $day }日の週

journal.window.shared.date.nav.week.option.month.day = { $slot1 }{ $slot2 }{ $month }{ $day }日の週

journal.window.shared.date.nav.week.previous = 先週

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.days.have = どの日に内容があるか読み込めませんでした。

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.months.have = どの月に内容があるか読み込めませんでした。

journal.window.shared.day.grid.calendar.year = { $slot1 }{ $year }年カレンダー

journal.window.shared.day.grid.cell.date.and.count = { $day_label }: { $quantity_label }

journal.window.shared.day.grid.cell.date.and.pending.count = { $day_label }: { $quantity_label }、集計待ち

journal.window.shared.day.grid.range.cleared = 範囲をクリアしました

journal.window.shared.day.grid.range.first = 範囲の開始: { $start_day }。終了日を選んでください。

journal.window.shared.day.grid.range.last = { $start_day }からの範囲を終了します

journal.window.shared.day.grid.range.shown = { $first_day }～{ $last_day }を表示中

journal.window.shared.day.grid.visible.text.less = 少ない

journal.window.shared.day.grid.visible.text.more = 多い

journal.window.shared.day.grid.visible.text.none = なし

journal.window.shared.day.grid.visible.text.open = 開く →

journal.window.shared.day.grid.visible.text.pending.rollup = 集計待ち

journal.window.shared.day.grid.visible.text.yes = はい

journal.window.shared.diagnostic.console.context = コンテキスト

journal.window.shared.diagnostic.console.reason.code = 理由コード

journal.window.shared.diagnostic.console.reference = 参照番号

journal.window.shared.diagnostic.console.server.reason = サーバーの理由

journal.window.shared.diagnostic.console.time = 時刻

journal.window.shared.diagnostic.console.visible.text.http = · HTTP

journal.window.shared.error.handler.window.explanation.couldn.t.load.part.of.this = このページの一部を読み込めませんでした。

journal.window.shared.error.handler.window.explanation.navigation.aborted.a.read = ページ遷移により読み取りが中断されました:

journal.window.shared.error.handler.window.explanation.something.on.this.page.didn.t = このページの一部がうまく動作しませんでした。

journal.window.shared.gate.drawer.audio.recordings.count = { $quantity ->
   *[other] 音声のある録音: { $count }件
}

journal.window.shared.gate.drawer.manual.tags.count = { $quantity ->
   *[other] 教えた発言: { $count }件
}

journal.window.shared.gate.drawer.median.length = 長さの中央値

journal.window.shared.gate.drawer.not.measured = なし

journal.window.shared.gate.drawer.open.label = まだ完了しない理由

journal.window.shared.gate.drawer.seconds = { $seconds }秒

journal.window.shared.gate.drawer.statement.median.required.seconds = 発言の長さの中央値{ $observed }秒（必要: { $minimum }秒）

journal.window.shared.gate.drawer.statement.median.seconds = 発言の長さの中央値{ $observed }秒

journal.window.shared.gate.drawer.statement.median.unavailable = 発言の長さの中央値: なし

journal.window.shared.gate.drawer.statement.median.unavailable.required.seconds = 発言の長さの中央値: なし（必要: { $minimum }秒）

journal.window.shared.gate.drawer.statements = 発言

journal.window.shared.gate.drawer.statements.observed.and.required.count = { $quantity ->
   *[other] ここまでの長い発言: { $observed }件（{ $minimum_quantity ->
       *[other] 必要: { $minimum }件
    }）
}

journal.window.shared.gate.drawer.statements.observed.count = { $quantity ->
   *[other] ここまでの長い発言: { $observed }件
}

journal.window.shared.gate.drawer.threshold = 必要: { $threshold }

journal.window.shared.gate.drawer.window.explanation.pick.longer.statements.when.you.teach = 声を教えるときは、長めの発言を選んでください。

journal.window.shared.gate.drawer.window.explanation.pick.statements.where.only.you.are = 自分だけが話している発言を選んでください。

journal.window.shared.gate.drawer.window.explanation.teach.a.few.more.of.your = 長めの発言をもう少し教えてください。

journal.window.shared.gate.drawer.window.explanation.voice.pattern.is.still.too.spread = 声のパターンがまだばらついています

journal.window.shared.gate.drawer.window.explanation.you.ve.taught.enough.to.save = 声を保存できるだけの発言がそろいました。

journal.window.shared.import.item.dated.label = { $label } · { $date }

journal.window.shared.entity.type.person = 人

journal.window.shared.entity.type.company = 組織

journal.window.shared.entity.type.project = プロジェクト

journal.window.shared.entity.type.tool = ツール

journal.window.shared.entity.type.place = 場所

journal.window.shared.entity.type.other = その他

journal.window.shared.import.item.kind.conversation = 会話

journal.window.shared.import.item.kind.document = 書類

journal.window.shared.import.item.kind.message = メッセージ

journal.window.shared.import.item.kind.messages = メッセージ

journal.window.shared.import.item.kind.note = メモ

journal.window.shared.import.item.kind.photo = 写真

journal.window.shared.import.item.kind.screenshot = スクリーンショット

journal.window.shared.import.item.kind.social = SNS

journal.window.shared.import.item.kind.transcript = 文字起こし

journal.window.shared.import.item.label = { $kind } · { $source }

journal.window.shared.import.item.source.apple.journal = ジャーナル（Apple）

journal.window.shared.import.item.source.apple.notes = メモ（Apple）

journal.window.shared.import.item.source.chatgpt = ChatGPT

journal.window.shared.import.item.source.claude = Claude

journal.window.shared.import.item.source.day.one = Day One

journal.window.shared.import.item.source.daylio = Daylio

journal.window.shared.import.item.source.email = メール

journal.window.shared.import.item.source.evernote = Evernote

journal.window.shared.import.item.source.facebook = Facebook

journal.window.shared.import.item.source.gemini = Gemini

journal.window.shared.import.item.source.google.keep = Google Keep

journal.window.shared.import.item.source.imported = インポート済み

journal.window.shared.import.item.source.linkedin = LinkedIn

journal.window.shared.import.item.source.mem = Mem

journal.window.shared.import.item.source.obsidian = Obsidian

journal.window.shared.import.item.source.old.blogs = 以前のブログ

journal.window.shared.import.item.source.pdf = PDF

journal.window.shared.import.item.text.unavailable = テキストはありません

journal.window.shared.leave.action = 離れる

journal.window.shared.leave.page.question = これを開くとページが再読み込みされ、作業途中の内容は失われます。このまま開きますか？

journal.window.shared.leave.question = 今ここを離れると、作業途中の内容は失われます。このまま離れますか？

journal.window.shared.list.next = { $items }、{ $next }

journal.window.shared.list.and = { $leading }と{ $last }

journal.window.shared.look.person.empty = ジャーナルに{ $person_name }の詳細がないか、その名前が統合または削除されています。

journal.window.shared.mount.workspace.button.label.try.again = 再試行

journal.window.shared.mount.workspace.section.heading.couldn.t.load.this.section = このセクションを読み込めませんでした

journal.window.shared.move.failed.place = { $place }を開けませんでした

journal.window.shared.move.failed.view = { $view }画面を開けませんでした

journal.window.shared.move.opening.place = { $place }を開いています…

journal.window.shared.move.opening.view = { $view }画面を開いています…

journal.window.shared.move.reload.action = 開く

journal.window.shared.move.reload.question = ジャーナルがアップデートされたため、これを開くとページを再読み込みします。ここで保存されていない内容は失われます。このまま開きますか？

journal.window.shared.question.visible.text.cancel = キャンセル

journal.window.shared.question.visible.text.name = 名前

journal.window.shared.report.error.journal.version = ジャーナル{ $slot1 }{ $version }

journal.window.shared.report.error.status.text.your.versions = 使っているバージョン

journal.window.shared.report.error.window.explanation.nothing.leaves.this.journal.until.you = サポートウェブサイトでフォームを送信するまで、このジャーナルから外に出るものはありません。

journal.window.shared.return.label = 「{ $view }」に戻る

journal.window.shared.return.position = { $position }/{ $total }

journal.window.shared.shell.boot.accessible.name.about = このアプリについて

journal.window.shared.shell.boot.accessible.name.connecting = 接続中

journal.window.shared.shell.boot.button.label.try.again = 再試行

journal.window.shared.shell.boot.section.heading.couldn.t.load.this.section = このセクションを読み込めませんでした

journal.window.shared.shell.boot.tooltip.connecting = 接続中

journal.window.shared.shell.boot.visible.text.more = その他

journal.window.shared.shell.boot.visible.text.reload.to.try.again = 再読み込みして、もう一度お試しください。

journal.window.shared.shell.boot.window.explanation.no.system.messages.this.session = このセッションにシステムメッセージはありません。

journal.window.shared.shell.boot.window.explanation.sending.reports.is.off = レポートの送信はオフです。

journal.window.shared.status.pane.accessible.label.browser.notifications.enabled = ブラウザの通知はオンです

journal.window.shared.status.pane.accessible.label.enable.browser.notifications = ブラウザの通知をオンにする

journal.window.shared.status.pane.accessible.label.notifications.blocked.update.in.browser.settings = 通知がブロックされています。ブラウザの設定で変更してください

journal.window.shared.status.pane.age.elapsed.day = { $quantity ->
   *[other] { $count }日前
}

journal.window.shared.status.pane.age.elapsed.hour = { $quantity ->
   *[other] { $count }時間前
}

journal.window.shared.status.pane.age.elapsed.minute = { $quantity ->
   *[other] { $count }分前
}

journal.window.shared.status.pane.age.elapsed.month = { $quantity ->
   *[other] { $count }か月前
}

journal.window.shared.status.pane.age.elapsed.second = { $quantity ->
   *[other] { $count }秒前
}

journal.window.shared.status.pane.age.elapsed.week = { $quantity ->
   *[other] { $count }週間前
}

journal.window.shared.status.pane.automatic.decline = オンにしない

journal.window.shared.status.pane.automatic.enable = オンにする

journal.window.shared.status.pane.automatic.held = アップデートは保留中です

journal.window.shared.status.pane.automatic.installs = 自動でインストール

journal.window.shared.status.pane.automatic.paused = 2回失敗したため、自動アップデートを停止しました。

journal.window.shared.status.pane.automatic.retry = 再試行

journal.window.shared.status.pane.automatic.updates = 自動でアップデート

journal.window.shared.status.pane.capture.device.attention = { $device }の確認が必要です

journal.window.shared.status.pane.capture.last.reached.day = { $since_day }以降、このデバイスからのデータがジャーナルに届いていません。

journal.window.shared.status.pane.capture.more.need.attention = { $quantity ->
   *[other] ほか{ $count }台も確認が必要です
}

journal.window.shared.status.pane.capture.rejected.upload.count = { $quantity ->
   *[other] { $count }件のアップロードが拒否されました。
}

journal.window.shared.status.pane.connected.elapsed.day = { $quantity ->
   *[other] { $count }日間接続中
}

journal.window.shared.status.pane.connected.elapsed.hour = { $quantity ->
   *[other] { $count }時間接続中
}

journal.window.shared.status.pane.connected.elapsed.minute = { $quantity ->
   *[other] { $count }分間接続中
}

journal.window.shared.status.pane.connected.elapsed.month = { $quantity ->
   *[other] { $count }か月間接続中
}

journal.window.shared.status.pane.connected.elapsed.second = { $quantity ->
   *[other] { $count }秒間接続中
}

journal.window.shared.status.pane.connected.elapsed.week = { $quantity ->
   *[other] { $count }週間接続中
}

journal.window.shared.status.pane.connection.just.now = たった今接続

journal.window.shared.status.pane.post.failed = 操作を完了できませんでした。もう一度お試しください。

journal.window.shared.status.pane.rejected.elapsed.day = { $quantity ->
   *[other] 最後に拒否された日時: { $count }日前
}

journal.window.shared.status.pane.rejected.elapsed.hour = { $quantity ->
   *[other] 最後に拒否された日時: { $count }時間前
}

journal.window.shared.status.pane.rejected.elapsed.minute = { $quantity ->
   *[other] 最後に拒否された日時: { $count }分前
}

journal.window.shared.status.pane.rejected.elapsed.month = { $quantity ->
   *[other] 最後に拒否された日時: { $count }か月前
}

journal.window.shared.status.pane.rejected.elapsed.second = { $quantity ->
   *[other] 最後に拒否された日時: { $count }秒前
}

journal.window.shared.status.pane.rejected.elapsed.week = { $quantity ->
   *[other] 最後に拒否された日時: { $count }週間前
}

journal.window.shared.status.pane.security.device.update.generic = { $device_name }のsolstoneアプリにセキュリティ修正が未適用です。

journal.window.shared.status.pane.security.device.update.version = { $device_name }のsolstoneアプリにセキュリティ修正が未適用です（{ $fixed_version }へアップデート）。

journal.window.shared.status.pane.security.journal.update.generic = ジャーナルにセキュリティ修正が未適用です。

journal.window.shared.status.pane.security.journal.update.version = ジャーナルにセキュリティ修正が未適用です（{ $fixed_version }へアップデート）。

journal.window.shared.status.pane.security.restart = ジャーナルを再起動

journal.window.shared.status.pane.security.unnamed.device.update.generic = いずれかのデバイスのsolstoneアプリにセキュリティ修正が未適用です。

journal.window.shared.status.pane.security.unnamed.device.update.version = いずれかのデバイスのsolstoneアプリにセキュリティ修正が未適用です（{ $fixed_version }へアップデート）。

journal.window.shared.status.pane.status.text.a.device.isn.t.reaching.your = デバイスがジャーナルに接続できていません。

journal.window.shared.status.pane.status.text.a.device.needs.attention = 確認が必要なデバイスがあります

journal.window.shared.status.pane.status.text.update.or.restart.it.on.that = そのデバイスでアップデートまたは再起動してください。正常にアップロードされると解消します。

journal.window.shared.status.pane.tooltip.browser.notifications.enabled = ブラウザの通知はオンです

journal.window.shared.status.pane.tooltip.enable.browser.notifications = ブラウザの通知をオンにする

journal.window.shared.status.pane.tooltip.notifications.blocked.update.in.browser.settings = 通知がブロックされています。ブラウザの設定で変更してください

journal.window.shared.status.pane.update.just.now = たった今更新

journal.window.shared.status.pane.updated.elapsed.day = { $quantity ->
   *[other] { $count }日前に更新
}

journal.window.shared.status.pane.updated.elapsed.hour = { $quantity ->
   *[other] { $count }時間前に更新
}

journal.window.shared.status.pane.updated.elapsed.minute = { $quantity ->
   *[other] { $count }分前に更新
}

journal.window.shared.status.pane.updated.elapsed.month = { $quantity ->
   *[other] { $count }か月前に更新
}

journal.window.shared.status.pane.updated.elapsed.second = { $quantity ->
   *[other] { $count }秒前に更新
}

journal.window.shared.status.pane.updated.elapsed.week = { $quantity ->
   *[other] { $count }週間前に更新
}

journal.window.shared.status.pane.version.current.up.to.date = v{ $current_version } · 最新の状態です

journal.window.shared.status.pane.version.package.repository.link = パッケージからインストールされています。システムのアップデーターからアップデートを受け取るには、solstoneリポジトリを追加してください: { $repository_link }

journal.window.shared.status.pane.version.unknown.up.to.date = バージョン不明 · 最新の状態です

journal.window.shared.status.pane.version.update.available = v{ $current_version } · { $notice_start }アップデート可能（v{ $available_version }）{ $notice_end }

journal.window.shared.status.pane.version.update.installed = v{ $current_version } · v{ $installed_version }がインストール済みで、次回のジャーナル起動時から使われます

journal.window.shared.status.pane.visible.text.a.security.update.is.installed.restart = セキュリティアップデートがインストールされています。完了するにはジャーナルを再起動してください。

journal.window.shared.status.pane.visible.text.couldn.t.check.for.security.updates = セキュリティアップデートを確認できませんでした。

journal.window.shared.status.pane.visible.text.device.status.is.unavailable.right.now = 現在、デバイスの状態を確認できません。

journal.window.shared.status.pane.visible.text.devices.are.adding.to.your.journal = デバイスがジャーナルにデータを追加しています

journal.window.shared.status.pane.visible.text.hide.details = 詳細を隠す

journal.window.shared.status.pane.visible.text.just.now = たった今

journal.window.shared.status.pane.visible.text.no.devices.are.running.the.solstone = まだsolstoneアプリを実行中のデバイスはありません。1台セットアップして、ジャーナルを始めてください。

journal.window.shared.status.pane.visible.text.no.messages.yet = メッセージはまだありません

journal.window.shared.status.pane.visible.text.no.notifications.held.back = 保留中の通知はありません

journal.window.shared.status.pane.visible.text.no.notifications.yet = 通知はまだありません

journal.window.shared.status.pane.visible.text.nothing.held.back.nothing.new = 保留中のものも、新しいものもありません

journal.window.shared.status.pane.visible.text.show.details = 詳細を表示

journal.window.shared.status.pane.visible.text.solstone.app.install.linux.packages = solstone.app/install#linux-packages

journal.window.shared.status.pane.visible.text.under.a.minute = 1分未満

journal.window.shared.status.pane.visible.text.unknown = 不明

journal.window.shared.status.pane.visible.text.update.status.unknown = アップデートがあるか確認できません

journal.window.shared.status.pane.visible.text.view.device.health = デバイスの状態を見る →

journal.window.shared.status.pane.visible.text.view.device.status = デバイスの状態を見る →

journal.window.shared.status.pane.window.explanation.a.device.hasn.t.added.to = 最近ジャーナルにデータを追加していないデバイスがあります。

journal.window.shared.status.pane.window.explanation.a.device.needs.attention = 確認が必要なデバイスがあります

journal.window.shared.status.pane.window.explanation.installed.from.a.package.updates.come = パッケージからインストールされています。アップデートはシステムのアップデーターから届きます。

journal.window.shared.status.pane.window.explanation.installs.on.a.connection.that.isn = 従量制課金接続でないときにインストール

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.and = 1日1回、ジャーナルとsolstoneアプリが新しいバージョンを確認し、バックグラウンドでインストールします。ジャーナルが自動で再起動することはありません。

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.checks = 1日1回、ジャーナルが新しいバージョンを確認し、バックグラウンドでインストールします。自動で再起動することはありません。

journal.window.shared.status.pane.window.explanation.update.your.journal.automatically = ジャーナルを自動でアップデートしますか？

journal.window.shared.status.pane.window.explanation.what.it.adds.isn.t.reaching = このデバイスからのデータがジャーナルに届いていません。

journal.window.shared.typed.discard = 入力した内容を破棄

journal.window.shared.typed.unsaved = ここに入力した内容は保存されていません: { $text }

journal.window.shared.websocket.label.a.device.hasn.t.added.recently = 最近データを追加していないデバイスがあります

journal.window.shared.websocket.label.a.device.needs.attention = 確認が必要なデバイスがあります

journal.window.shared.websocket.label.attention = 要確認

journal.window.shared.websocket.label.can.t.confirm = 確認できません

journal.window.shared.websocket.label.connecting = 接続中

journal.window.shared.websocket.label.disconnected = 切断済み

journal.window.shared.websocket.label.going.in = 受け取り中

journal.window.shared.websocket.label.no.devices.connected = 接続中のデバイスはありません

journal.window.shared.websocket.label.reconnect.now = 今すぐ再接続

journal.window.shared.websocket.label.show.details = 詳細を表示

journal.window.shared.websocket.message.last.reconnect.attempt.failed = 前回の再接続に失敗しました。

journal.window.shared.websocket.message.live.updates.connected = リアルタイム更新に接続済み

journal.window.shared.websocket.message.reconnecting.some.features.may.be.delayed = 再接続しています。一部の機能が遅れることがあります

journal.window.shared.websocket.modal.action.try.now = 今すぐ試す

journal.window.shared.websocket.modal.action.trying = 試しています…

journal.window.shared.websocket.modal.helper.long = 引き続き試しています。ジャーナルが実行中で、ネットワークにつながっていることを確認してください。

journal.window.shared.websocket.modal.offline.helper = オンラインに戻ると自動で再試行します。

journal.window.shared.websocket.modal.offline.status = このデバイスはオフラインです

journal.window.shared.websocket.modal.sr.lost = 接続が切れました。ジャーナルに再接続しています。

journal.window.shared.websocket.modal.sr.offline = このデバイスはオフラインです。オンラインに戻ると再試行します。

journal.window.shared.websocket.modal.sr.reconnected = ジャーナルに再接続しました。

journal.window.shared.websocket.modal.sr.still.trying = 引き続きジャーナルへの再接続を試しています。

journal.window.shared.websocket.modal.status.trying = 試行中 · { $attempt }回目

journal.window.shared.websocket.modal.status.waiting = { $quantity ->
   *[other] { $seconds }秒後に再試行 · ここまで{ $attempts }回
}

journal.window.shared.websocket.modal.title = ジャーナルへ再接続しています

journal.window.shared.websocket.reconnect.failed.history = 前回の再接続に失敗しました。最近の試行: { $attempt_times }

journal.window.shared.websocket.reconnect.failed.no.history = 前回の再接続に失敗しました。再接続の試行履歴はまだありません。

journal.window.shared.websocket.title.connection.lost = 接続が切れました

journal.window.shared.websocket.title.reconnected = 再接続しました

journal.window.shared.write.again.action = 新しい変更を実行

journal.window.shared.write.again.question = 以前の変更はすでに反映されたか、これから反映される可能性があります。それでも今回の新しい変更を実行しますか？

journal.window.shared.write.not.sent = 行った変更は保存されませんでした。もう一度お試しください。

journal.window.shared.write.unconfirmed = 行った変更が反映されたか確認できませんでした。すでに反映されている可能性があるため、もう一度試す前に確認してください。

journal.window.year.copy.days.days = 日

journal.window.year.copy.days.lede.location = 各マスは1日を表し、位置情報の項目の件数に応じて色分けされます。

journal.window.year.copy.days.lede.activities = 各マスは1日を表し、アクティビティの件数に応じて色分けされます。

journal.window.year.copy.days.lede.experiences = 各マスは1日を表し、体験の件数に応じて色分けされます。

journal.window.year.copy.empty.action.see.your.sources = ソースを見る

journal.window.year.copy.empty.detail.once.your.journal.has.activities.places = ある日のアクティビティ、場所、名前のいずれかがジャーナルに入ると、その年がここに表示されます。

journal.window.year.copy.empty.nothing.here.yet = まだ何もありません。

journal.window.year.copy.error.this.didn.t.load = 読み込めませんでした。

journal.window.year.copy.find.find.a.place.or.a.name = 場所や名前を探す

journal.window.year.copy.layer.label.what.to.count = 数える対象

journal.window.year.copy.names.unavailable.names.aren.t.listed.your.journal = 名前は表示されません: どれを除外するかをジャーナルが確認できませんでした。

journal.window.year.copy.other.names.other.names = ほかの名前

journal.window.year.copy.peek.hint.choose.a.row.or.a.week = 行またはその中の週を選ぶと、該当する日を確認できます。

journal.window.year.copy.places.places = 地図上の場所

journal.window.year.copy.places.unavailable.places.aren.t.listed.the.place = 場所は表示されません: ジャーナル付属の地名を読み取れませんでした。

journal.window.year.copy.retry.try.again = 再試行

journal.window.year.copy.step.label.other.years = ほかの年

journal.window.year.copy.switch.label.how.to.see.this.year = この年の見方

journal.window.year.copy.threads.lede.each.row.is.a.place.or = 各行はジャーナルが見つけた場所または名前で、日数が多い順に並びます。各バーは1週間を表し、その場所や名前が登場する日数に応じて色分けされます。

journal.window.year.copy.threads.threads = よく出てくる名前と場所

journal.window.year.copy.title.year = 年

journal.window.year.copy.week.after.the.later.week.with.days.on = この行で該当する日がある次の週

journal.window.year.copy.week.before.the.earlier.week.with.days.on = この行で該当する日がある前の週

journal.window.year.days.empty = { $year }年にはこの種類の項目はありません。

journal.window.year.days.scroll.earlier = 左にスクロールして前の月を表示

journal.window.year.months.label.apr = 4月

journal.window.year.months.label.aug = 8月

journal.window.year.months.label.dec = 12月

journal.window.year.months.label.feb = 2月

journal.window.year.months.label.jan = 1月

journal.window.year.months.label.jul = 7月

journal.window.year.months.label.jun = 6月

journal.window.year.months.label.mar = 3月

journal.window.year.months.label.may = 5月

journal.window.year.months.label.nov = 11月

journal.window.year.months.label.oct = 10月

journal.window.year.months.label.sep = 9月

journal.window.year.source.or.date.unit.label.activities = アクティビティ

journal.window.year.source.or.date.unit.label.activity = アクティビティ

journal.window.year.source.or.date.unit.label.experience = 体験

journal.window.year.source.or.date.unit.label.experiences = 体験

journal.window.year.source.or.date.unit.label.location = 位置情報

journal.window.year.source.or.date.unit.label.no.activities = アクティビティなし

journal.window.year.source.or.date.unit.label.no.experiences = 体験なし

journal.window.year.source.or.date.unit.label.no.location = 位置情報なし

journal.window.year.source.or.date.unit.label.record = 項目

journal.window.year.source.or.date.unit.label.records = 項目

journal.window.year.thread.cell.week.days = { $days_quantity ->
   *[other] { $thread_name }、{ $week_start }の週: { $days_count }日
}

journal.window.year.thread.days.in.year = { $days_quantity ->
   *[other] { $year }年に{ $days_count }日登場します（{ $first_day }～{ $last_day }、{ $weeks_quantity ->
       *[other] { $weeks_count }週にわたります
    }）。
}

journal.window.year.thread.empty = { $year }年に場所や名前はありません。

journal.window.year.thread.find.empty = { $year }年にその名前の項目はありません。

journal.window.year.thread.group.name.count = { $total_quantity ->
   *[other] 名前{ $total_count }件
}

journal.window.year.thread.group.place.count = { $total_quantity ->
   *[other] 場所{ $total_count }か所
}

journal.window.year.thread.group.came.up.once = 1日だけ登場

journal.window.year.thread.group.seen.once = 1日だけ登場

journal.window.year.thread.jump.to.first.day = { $first_day }から表示

journal.window.year.thread.list.empty = { $year }年に表示できる項目はありません。

journal.window.year.thread.week.day.links = { $days_quantity ->
   *[other] この週の{ $days_count }日: { $day_links }
}

journal.window.year.thread.week.range = { $start_day }～{ $end_day }の週

journal.window.year.threads.show.more = さらに表示（残り{ $remaining }件）

journal.window.year.type.labels.organization.organizations = 組織

journal.window.year.type.labels.person.people = 人

journal.window.year.type.labels.place.named.places = ジャーナルに出てきた場所

journal.window.year.type.labels.project.projects = プロジェクト

journal.window.year.type.labels.tool.tools = ツール

journal.window.year.view.empty = { $year }年には、ここに表示する項目はありません。

journal.window.year.year.invalid = その年は使えませんでした。

journal.window.year.year.invalid.detail = 年が無効です。YYYYの形式で指定してください

journal.window.activity.type.meeting = 会議

journal.window.activity.type.coding = コーディング

journal.window.activity.type.browsing = ブラウジング

journal.window.activity.type.email = メール

journal.window.activity.type.messaging = メッセージ

journal.window.activity.type.ai.conversation = AIとの会話

journal.window.activity.type.writing = 執筆

journal.window.activity.type.reading = 読書・閲覧

journal.window.activity.type.video = 動画

journal.window.activity.type.media = メディア

journal.window.activity.type.gaming = ゲーム

journal.window.activity.type.social = ソーシャル

journal.window.activity.type.planning = 計画

journal.window.activity.type.productivity = 仕事効率化

journal.window.activity.type.terminal = ターミナル

journal.window.activity.type.design = デザイン

journal.window.activity.type.music = 音楽

journal.window.activity.type.idle = 操作なし

journal.window.activity.type.workout = ワークアウト

journal.window.activity.type.sleep = 睡眠

journal.window.activity.type.mindfulness = マインドフルネス

journal.window.activity.type.nap = 昼寝
