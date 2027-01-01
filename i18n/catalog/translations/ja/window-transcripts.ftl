journal.setup.folder.change = フォルダを変更

journal.setup.folder.continue = 続ける

journal.setup.folder.help = ジャーナルのコンピューター上でジャーナルを保管している場所です。

journal.setup.folder.title = ジャーナルのフォルダ

journal.setup.help.text = 困ったことや質問はありますか？

journal.setup.identity.ca.invalid = 無効なローカルCA: { $detail }

journal.setup.identity.ca.randomness.unavailable = システムのCSPRNGは利用できません

journal.setup.identity.foreign = このインストールは検証できませんでした。{ $paragraph }詳細: { $error }{ $paragraph }このコンピューターのコマンドラインツールまたはバックグラウンドサポートは別の{ $platform }インストールがセットアップしたため、何も変更しませんでした。

journal.setup.identity.invalid = ローカルリンクの状態が無効です: { $detail }

journal.setup.identity.io.error = { $path }: { $error }

journal.setup.identity.locations = このインストールは検証できませんでした。{ $paragraph }詳細: { $error }{ $paragraph }セットアップの復旧場所は利用できません: { $location_error }

journal.setup.identity.lock.timeout = { $seconds }秒以内に{ $path }のロックを取得できませんでした

journal.setup.identity.mark.asset.invalid = しるしの素材が無効です: { $detail }

journal.setup.identity.mark.jid.invalid = 無効なジャーナルID: { $detail }

journal.setup.identity.no.candidate = 準備済みのリンクのアイデンティティ候補はありません

journal.setup.identity.program.folder = 再インストールまたはアンインストールすると、このプログラムフォルダは削除されます。プログラムフォルダの外をジャーナルの保存先に選んでください。すでにこの中にジャーナルがある場合は、journalアプリを終了してください。セットアップが完了している場合は、`solstone journal service stop`を実行し、次に`solstone journal service uninstall`を実行して、成功するまで待ってください。再インストールまたはアンインストールする前に、ジャーナルのフォルダ全体をプログラムフォルダの外へ移動し、`solstone journal setup --accept-existing-journal --journal "D:\journal"`（D:\journalは移動先のパスに置き換えます）で新しい場所を選択してください。

journal.setup.identity.recover = このインストールは検証できませんでした。{ $paragraph }詳細: { $error }{ $paragraph }復旧するには、サービスを停止してこのインストールのセットアップ生成物を削除し、`{ $setup }`をもう一度実行してください:{ $stop_service }{ $steps }{ $paragraph }ジャーナル本体には何も触れていません。これらの中に記憶は保管されていません。

journal.setup.identity.spki.invalid = ジャーナルのSPKIが無効です: { $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = ローカルリンクの状態が無効です: CAバンドルがディレクトリではありません

journal.setup.identity.state.candidate.ca.is.not.a.directory = ローカルリンクの状態が無効です: 候補CAがディレクトリではありません

journal.setup.identity.state.candidate.cert.pem = ローカルリンクの状態が無効です: { $candidate_cert }: { $error }

journal.setup.identity.state.candidate.directory = ローカルリンクの状態が無効です: 候補ディレクトリ: { $error }

journal.setup.identity.state.candidate.private.pem = ローカルリンクの状態が無効です: { $candidate_key }: { $error }

journal.setup.identity.state.cert.pem = ローカルリンクの状態が無効です: { $cert_file }: { $error }

journal.setup.identity.state.identity.directory = ローカルリンクの状態が無効です: アイデンティティディレクトリ: { $error }

journal.setup.identity.state.private.pem = ローカルリンクの状態が無効です: { $key_file }: { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = ローカルリンクの状態が無効です: 状態の{ $identity_key }がCA公開鍵と一致しません

journal.setup.identity.state.state.json = ローカルリンクの状態が無効です: { $state_file }: { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = ローカルリンクの状態が無効です: { $state_file }の{ $identity_key }がありません

journal.setup.identity.state.state.json.locked.at.is.missing = ローカルリンクの状態が無効です: { $state_file }の{ $locked_key }がありません

journal.setup.identity.state.state.json.must.be.an.object = ローカルリンクの状態が無効です: { $state_file }はオブジェクトである必要があります

journal.setup.identity.uncertain = このインストールは検証できませんでした。{ $paragraph }詳細: { $error }{ $paragraph }セットアップはコマンドラインツールやバックグラウンドサポートがどのインストールに属するかを判定できませんでした。そのまま残し、サポートへの依頼にこの詳細を含めてください。

journal.setup.identity.windows = このインストールは検証できませんでした。{ $paragraph }詳細: { $error }{ $paragraph }復旧するには、まず`{ $uninstall }`を実行してください。失敗した場合はここで止め、サポートへの依頼にこの詳細を含めてください。成功した場合は{ $shell }で次のコマンドを実行してから、`{ $setup }`をもう一度実行してください:{ $commands }{ $paragraph }ジャーナル本体には何も触れていません。これらの中に記憶は保管されていません。

journal.setup.thinking.change = 変更

journal.setup.thinking.check.unknown = ローカルセットアップを確認できませんでした。

journal.setup.thinking.choose.later = 準備ができたら思考を選んでください。それまでジャーナルはすべてを残します。

journal.setup.thinking.default.line = ジャーナルのコンピューター上 · { $size }

journal.setup.thinking.later = あとで決める

journal.setup.thinking.requirements = 要件

journal.setup.thinking.size.unknown = ダウンロードサイズは利用できません

journal.window.dashboard.lock.delete = 1桁削除

journal.window.dashboard.lock.demo = このダッシュボードを公開するには、PINのないジャーナルのコピーを別に準備してください。

journal.window.dashboard.lock.enter = 確定

journal.window.dashboard.lock.forgot = PINを忘れましたか？

journal.window.dashboard.lock.heading = ジャーナルのダッシュボードはロックされています

journal.window.dashboard.lock.import.hint = ロックを解除すると、インポート画面が開きます。

journal.window.dashboard.lock.memories = 記憶はジャーナルの中に残ります。

journal.window.dashboard.lock.now = ロック

journal.window.dashboard.lock.now.hint = 今すぐダッシュボードをロック

journal.window.dashboard.lock.other = 応答したのは、自分のジャーナルではない可能性があります。開いていた内容は非表示になっており、失われてはいません。「再試行」を選んでください。それでもこの表示が出る場合は、「今日へ移動」を選んで、応答したジャーナルで最初から始めてください。

journal.window.dashboard.lock.prompt = ジャーナルのPINを入力してください

journal.window.dashboard.lock.prompt.switched = このジャーナルのPINを入力してください

journal.window.dashboard.lock.recover = ジャーナルがあるデバイスで、journalアプリの「ダッシュボードのPINを削除」を選んでください。ジャーナルがコンピューター上にある場合は、そこでこのコマンドを実行できます。

journal.window.dashboard.lock.retry = 再試行

journal.window.dashboard.lock.retry.detail = ジャーナルへの接続を確認してから、もう一度お試しください。

journal.window.dashboard.lock.switched = これは、前にここにあったジャーナルではありません。このジャーナルを開きたい場合だけPINを入力してください。

journal.window.dashboard.lock.switched.check = PINを入力する前に、これがどのジャーナルか確認してください。

journal.window.dashboard.lock.unavailable = ジャーナルに接続できません

journal.window.dashboard.lock.unsure = これが自分のジャーナルかどうか判別できません

journal.window.dashboard.lock.wait = 入力ミスが多すぎます。しばらく待ってから、もう一度お試しください。

journal.window.dashboard.lock.wrong = PINが違います。もう一度お試しください。

journal.window.devices.inspect.aria = { $device }を調べる

journal.window.devices.security.update.needed = セキュリティアップデートが必要

journal.window.devices.security.version.running = { $installed }を実行中 · { $fixed_in }以降にアップデートしてください

journal.window.devices.security.version.target = { $fixed_in }以降にアップデートしてください

journal.window.map.accessible.name.edit.this.place = この場所の編集

journal.window.map.accessible.name.location.accuracy = 位置の精度

journal.window.map.accessible.name.map = 地図

journal.window.map.accessible.name.map.of.the.records.listed.here = ここに一覧表示されている項目の地図（町と境界線付き）

journal.window.map.accessible.name.more.of.your.location = 位置情報の詳細

journal.window.map.accessible.name.other.weeks.and.this.month = ほかの週とこの月

journal.window.map.accessible.name.the.day.in.order = この日の流れ（時間順）

journal.window.map.accessible.name.the.stops.across.the.day.shown = 下の一覧に表示される、この日の立ち寄り先

journal.window.map.accessible.name.visits.and.stays.across.the.day = この日の訪問と滞在

journal.window.map.accessible.name.zoom = 拡大率

journal.window.map.accessible.name.zoom.in = 拡大

journal.window.map.accessible.name.zoom.out = 縮小

journal.window.map.accuracy.download.button = { $size }をダウンロード

journal.window.map.accuracy.download.explanation = { $slot1 }{ $slot2 }{ $slot3 }からダウンロードする{ $size }のデータです。全員に同じファイルが配信されるため、ダウンロードしたことから、どこに行ったかがわかることはありません。名前はお使いのコンピューター上で調べます。

journal.window.map.accuracy.download.progress = 位置の精度をダウンロードしています:{ $slot1 }{ $received }{ $slot2 }/{ $slot3 }{ $total }。ダウンロード中もジャーナルを使い続けられます。

journal.window.map.accuracy.explanation.names = スマートフォンが報告した訪問には、誤差の範囲内にある場所から名前が付きます: 「{ $slot1 }付近」。

journal.window.map.accuracy.explanation.outlines = スマートフォンが報告した訪問には、訪問先の建物、公園、またはキャンパスと、誤差の範囲内にある場所から名前が付きます: 「場所: { $slot1 }」、「{ $slot2 }付近」。

journal.window.map.accuracy.offered.names = 位置の精度を使うと、スマートフォンが報告した訪問には、誤差の範囲内にある場所から名前が付きます: 「{ $slot1 }付近」。

journal.window.map.accuracy.offered.outlines = 位置の精度を使うと、スマートフォンが報告した訪問には、訪問先の建物、公園、またはキャンパスと、誤差の範囲内にある場所から名前が付きます: 「場所: { $slot1 }」、「{ $slot2 }付近」。

journal.window.map.accuracy.remove.effect = { $storage }の空き容量が増えます。場所の名前は近くの町名に戻ります。

journal.window.map.accuracy.status.verification.unavailable = インストール済みの位置精度パックを検証できませんでした

journal.window.map.accuracy.storage.insufficient = 空き容量が足りません。位置の精度には{ $required_storage }以上の空き容量と、少しの余裕が必要です。

journal.window.map.accuracy.update.available = 位置の精度はオンです。updates.solstone.appから新しいダウンロードが利用できます: { $size }。

journal.window.map.area.label.at.place = 場所:{ $slot1 }{ $name }

journal.window.map.area.label.inside = { $slot1 }{ $place }内

journal.window.map.area.label.inside.qualified = { $slot1 }{ $place }{ $slot2 }{ $qualifier }内

journal.window.map.area.label.near = { $slot1 }{ $place }{ $slot2 }{ $qualifier }付近

journal.window.map.area.label.near.place = { $slot1 }{ $name }付近

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = 近くに名前の付いた町がない場所

journal.window.map.attribution.base = 町のデータ: { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · 境界線: Natural Earth

journal.window.map.attribution.outlines = 町のデータ: { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · 境界線: Natural Earth · 場所と輪郭: { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = 町のデータ: { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · 境界線: Natural Earth · 場所: { $overture_start }Overture Maps{ $overture_end }

journal.window.map.button.label.clear = 選択を解除

journal.window.map.button.label.download.again = もう一度ダウンロード

journal.window.map.button.label.fit = 全体を表示

journal.window.map.button.label.remove.location.accuracy = 位置精度パックを削除

journal.window.map.button.label.save = 保存

journal.window.map.button.label.show.on.the.map = 地図に表示

journal.window.map.button.label.update = アップデート

journal.window.map.calendar.day.name = { $state ->
    [stops] { $date }、立ち寄り先あり
    [elsewhere] { $date }、ほかの場所に立ち寄り先あり: { $places }
    [no-stops] { $date }、立ち寄り先なし
    [no-location] { $date }、位置情報なし
    [unreadable] { $date }、位置情報を読み取れませんでした
    [kept] { $date }、位置情報あり
   *[unknown] { $date }、{ $state_label }
}

journal.window.map.calendar.day.name.selected = { $state ->
    [stops] { $date }、立ち寄り先あり、選択したエリアに立ち寄り先あり
    [elsewhere] { $date }、ほかの場所に立ち寄り先あり: { $places }、選択したエリアに立ち寄り先あり
    [no-stops] { $date }、立ち寄り先なし、選択したエリアに立ち寄り先あり
    [no-location] { $date }、位置情報なし、選択したエリアに立ち寄り先あり
    [unreadable] { $date }、位置情報を読み取れませんでした、選択したエリアに立ち寄り先あり
    [kept] { $date }、位置情報あり、選択したエリアに立ち寄り先あり
   *[unknown] { $date }、{ $state_label }、選択したエリアに立ち寄り先あり
}

journal.window.map.calendar.group.accessible.name = { $slot1 }{ $month }の日付。矢印キーで日付を移動できます。

journal.window.map.calendar.location.kept = 位置情報あり

journal.window.map.calendar.location.none = 位置情報なし

journal.window.map.calendar.stops.elsewhere = ほかの場所に立ち寄り先あり

journal.window.map.calendar.stops.here = ここに立ち寄り先あり

journal.window.map.calendar.stops.none = 立ち寄り先なし

journal.window.map.count.area = { $quantity ->
   *[other] エリア{ $count }か所
}

journal.window.map.count.day = { $quantity ->
   *[other] { $count }日
}

journal.window.map.count.night = { $quantity ->
   *[other] { $count }泊
}

journal.window.map.count.photo = { $quantity ->
   *[other] 写真{ $count }枚
}

journal.window.map.count.photo.over = { $quantity ->
   *[other] { $duration }の間に写真{ $count }枚
}

journal.window.map.count.reading = { $quantity ->
   *[other] 位置の読み取り{ $count }件
}

journal.window.map.count.spot = { $quantity ->
   *[other] { $count }地点
}

journal.window.map.count.visit = { $quantity ->
   *[other] 訪問{ $count }件
}

journal.window.map.date.long = { $slot1 }{ $slot2 }{ $month }{ $day }日（{ $weekday }）

journal.window.map.date.short = { $slot1 }{ $month }{ $day }日

journal.window.map.date.short.weekday = { $slot1 }{ $date }（{ $weekday }）

journal.window.map.date.short.weekday.comma = { $slot1 }{ $date }（{ $weekday }）

journal.window.map.date.short.year = { $slot1 }{ $slot2 }{ $year }年{ $month }{ $day }日

journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $slot1 }{ $slot2 }{ $first }～{ $last }

journal.window.map.day.location.none = { $date }の位置情報がジャーナルにありません。位置情報が一時停止またはオフになっていたか、スマートフォンがジャーナルに接続できなかった可能性があります。どちらなのかはジャーナルにはわかりません。

journal.window.map.device.android.phone = { $slot1 }スマートフォン

journal.window.map.device.android.tablet = { $slot1 }タブレット

journal.window.map.device.detail.tier.balanced = solstoneアプリの詳細度: { $level_start }場所と行き来{ $level_end }。

journal.window.map.device.detail.tier.full = solstoneアプリの詳細度: { $level_start }全体像{ $level_end }。

journal.window.map.device.detail.tier.light = solstoneアプリの詳細度: { $level_start }場所のみ{ $level_end }。

journal.window.map.device.from = 送信元:{ $slot1 }{ $device }

journal.window.map.device.from.android.phone = お使いのandroidスマートフォンから

journal.window.map.device.from.android.phone.named = お使いのandroidスマートフォン（{ $device_name }）から

journal.window.map.device.from.android.tablet = お使いのandroidタブレットから

journal.window.map.device.from.android.tablet.named = お使いのandroidタブレット（{ $device_name }）から

journal.window.map.device.from.checkin = { $quantity ->
   *[other] チェックインから
}

journal.window.map.device.from.ipad = お使いのipadから

journal.window.map.device.from.ipad.named = お使いのipad（{ $device_name }）から

journal.window.map.device.from.iphone = お使いのiphoneから

journal.window.map.device.from.iphone.named = お使いのiphone（{ $device_name }）から

journal.window.map.device.from.phone = お使いのスマートフォンから

journal.window.map.device.from.phone.named = お使いのスマートフォン（{ $device_name }）から

journal.window.map.device.from.photo = { $quantity ->
   *[other] 写真から
}

journal.window.map.device.from.tablet = お使いのタブレットから

journal.window.map.device.from.tablet.named = お使いのタブレット（{ $device_name }）から

journal.window.map.device.from.watch = お使いのスマートウォッチから

journal.window.map.device.from.watch.named = お使いのスマートウォッチ（{ $device_name }）から

journal.window.map.device.interrupted.android.phone = { $quantity ->
   *[other] お使いのandroidスマートフォンから、この日に位置情報が{ $count }回中断されたと報告がありました。
}

journal.window.map.device.interrupted.android.phone.twice = お使いのandroidスマートフォンから、この日に位置情報が2回中断されたと報告がありました。

journal.window.map.device.interrupted.android.tablet = { $quantity ->
   *[other] お使いのandroidタブレットから、この日に位置情報が{ $count }回中断されたと報告がありました。
}

journal.window.map.device.interrupted.android.tablet.twice = お使いのandroidタブレットから、この日に位置情報が2回中断されたと報告がありました。

journal.window.map.device.interrupted.ipad = { $quantity ->
   *[other] お使いのipadから、この日に位置情報が{ $count }回中断されたと報告がありました。
}

journal.window.map.device.interrupted.ipad.twice = お使いのipadから、この日に位置情報が2回中断されたと報告がありました。

journal.window.map.device.interrupted.iphone = { $quantity ->
   *[other] お使いのiphoneから、この日に位置情報が{ $count }回中断されたと報告がありました。
}

journal.window.map.device.interrupted.iphone.twice = お使いのiphoneから、この日に位置情報が2回中断されたと報告がありました。

journal.window.map.device.interrupted.phone = { $quantity ->
   *[other] お使いのスマートフォンから、この日に位置情報が{ $count }回中断されたと報告がありました。
}

journal.window.map.device.interrupted.phone.twice = お使いのスマートフォンから、この日に位置情報が2回中断されたと報告がありました。

journal.window.map.device.interrupted.tablet = { $quantity ->
   *[other] お使いのタブレットから、この日に位置情報が{ $count }回中断されたと報告がありました。
}

journal.window.map.device.interrupted.tablet.twice = お使いのタブレットから、この日に位置情報が2回中断されたと報告がありました。

journal.window.map.device.interrupted.unknown = { $quantity ->
   *[other] お使いの{ $device }から、この日に位置情報が{ $count }回中断されたと報告がありました。
}

journal.window.map.device.interrupted.unknown.twice = お使いの{ $device }から、この日に位置情報が2回中断されたと報告がありました。

journal.window.map.device.interrupted.watch = { $quantity ->
   *[other] お使いのスマートウォッチから、この日に位置情報が{ $count }回中断されたと報告がありました。
}

journal.window.map.device.interrupted.watch.twice = お使いのスマートウォッチから、この日に位置情報が2回中断されたと報告がありました。

journal.window.map.device.phone = スマートフォン

journal.window.map.device.possessive = { $slot1 }お使いの{ $device }

journal.window.map.device.possessive.named = { $slot1 }{ $slot2 }お使いの{ $device }（{ $name }）

journal.window.map.device.precision.off = お使いの{ $device }でsolstoneの正確な位置情報がオフになっているため、読み取りでは建物ではなく町の名前が表示されます。

journal.window.map.device.precision.off.android.phone = お使いのandroidスマートフォンでsolstoneの正確な位置情報がオフになっているため、読み取りでは建物ではなく町の名前が表示されます。

journal.window.map.device.precision.off.android.tablet = お使いのandroidタブレットでsolstoneの正確な位置情報がオフになっているため、読み取りでは建物ではなく町の名前が表示されます。

journal.window.map.device.precision.off.ipad = お使いのipadでsolstoneの正確な位置情報がオフになっているため、読み取りでは建物ではなく町の名前が表示されます。

journal.window.map.device.precision.off.iphone = お使いのiphoneでsolstoneの正確な位置情報がオフになっているため、読み取りでは建物ではなく町の名前が表示されます。

journal.window.map.device.precision.off.phone = お使いのスマートフォンでsolstoneの正確な位置情報がオフになっているため、読み取りでは建物ではなく町の名前が表示されます。

journal.window.map.device.precision.off.tablet = お使いのタブレットでsolstoneの正確な位置情報がオフになっているため、読み取りでは建物ではなく町の名前が表示されます。

journal.window.map.device.precision.off.watch = お使いのスマートウォッチでsolstoneの正確な位置情報がオフになっているため、読み取りでは建物ではなく町の名前が表示されます。

journal.window.map.device.stay.android.phone = お使いのandroidスマートフォンからの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.android.phone.named = お使いのandroidスマートフォン（{ $device_name }）からの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.android.tablet = お使いのandroidタブレットからの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.android.tablet.named = お使いのandroidタブレット（{ $device_name }）からの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.ipad = お使いのipadからの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.ipad.named = お使いのipad（{ $device_name }）からの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.iphone = お使いのiphoneからの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.iphone.named = お使いのiphone（{ $device_name }）からの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.phone = お使いのスマートフォンからの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.phone.named = お使いのスマートフォン（{ $device_name }）からの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.tablet = お使いのタブレットからの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.tablet.named = お使いのタブレット（{ $device_name }）からの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.watch = お使いのスマートウォッチからの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.stay.watch.named = お使いのスマートウォッチ（{ $device_name }）からの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.device.tablet = タブレット

journal.window.map.device.visit.android.phone = お使いのandroidスマートフォンが報告した訪問

journal.window.map.device.visit.android.phone.named = お使いのandroidスマートフォン（{ $device_name }）が報告した訪問

journal.window.map.device.visit.android.tablet = お使いのandroidタブレットが報告した訪問

journal.window.map.device.visit.android.tablet.named = お使いのandroidタブレット（{ $device_name }）が報告した訪問

journal.window.map.device.visit.ipad = お使いのipadが報告した訪問

journal.window.map.device.visit.ipad.named = お使いのipad（{ $device_name }）が報告した訪問

journal.window.map.device.visit.iphone = お使いのiphoneが報告した訪問

journal.window.map.device.visit.iphone.named = お使いのiphone（{ $device_name }）が報告した訪問

journal.window.map.device.visit.phone = お使いのスマートフォンが報告した訪問

journal.window.map.device.visit.phone.named = お使いのスマートフォン（{ $device_name }）が報告した訪問

journal.window.map.device.visit.tablet = お使いのタブレットが報告した訪問

journal.window.map.device.visit.tablet.named = お使いのタブレット（{ $device_name }）が報告した訪問

journal.window.map.device.visit.watch = お使いのスマートウォッチが報告した訪問

journal.window.map.device.visit.watch.named = お使いのスマートウォッチ（{ $device_name }）が報告した訪問

journal.window.map.disclosure.label.how.nights.are.counted = 宿泊数の数え方

journal.window.map.disclosure.label.how.places.are.worked.out = 場所の算出方法

journal.window.map.disclosure.label.how.the.month.is.drawn = 月表示の仕組み

journal.window.map.disclosure.label.how.this.is.drawn = 描画の仕組み

journal.window.map.disclosure.label.licences = ライセンス

journal.window.map.disclosure.label.why.these.words = この表記の理由

journal.window.map.entry.area.town.away.reason = { $town }（{ $distance }先）がこのエリアを最もよく表す町です。

journal.window.map.entry.checkin.within.inside.place = チェックインの位置の誤差は{ $margin }以内で、その範囲はすべて{ $place }の中にあります。

journal.window.map.entry.checkin.within.near.place = { $place }は{ $distance }先にあり、チェックインの位置の誤差は{ $margin }以内です。

journal.window.map.entry.checkin.within.near.place.category = { $place }（{ $category }）は{ $distance }先にあり、チェックインの位置の誤差は{ $margin }以内です。

journal.window.map.entry.checkin.margin.too.wide = このチェックインの場所は町やエリア全体を指している可能性があり、建物や近くの場所を特定するには広すぎます。

journal.window.map.entry.checkin.within = チェックインの位置は、誤差の範囲を含めて{ $area }の中にあります。

journal.window.map.entry.lines.unreadable = { $quantity ->
   *[other] ジャーナルが読み取れなかった{ $count }行
}

journal.window.map.entry.margin.within = その範囲全体が{ $area }の中にあります。

journal.window.map.entry.open.arrival = { $departure }まで、到着時刻は不明

journal.window.map.entry.open.departure = { $arrival }から、出発時刻の報告なし

journal.window.map.entry.photo.within.inside.place = 写真の位置の誤差は{ $margin }以内で、その範囲はすべて{ $place }の中にあります。

journal.window.map.entry.photo.within.near.place = { $place }は{ $distance }先にあり、写真の位置の誤差は{ $margin }以内です。

journal.window.map.entry.photo.within.near.place.category = { $place }（{ $category }）は{ $distance }先にあり、写真の位置の誤差は{ $margin }以内です。

journal.window.map.entry.photo.within.too.wide = 写真の位置の誤差は{ $margin }以内で、建物や近くの場所を特定するには広すぎます。

journal.window.map.entry.photo.within = 写真の位置は、誤差の範囲を含めて{ $area }の中にあります。

journal.window.map.entry.precision.approximate = おおよそ

journal.window.map.entry.readings.rough = { $quantity ->
   *[other] { $count }件は精度が低く、誤差の範囲が{ $distance }以上です
}

journal.window.map.entry.readings.within = ここにある位置の読み取りは、どれも誤差の範囲を含めて{ $area }の中にあります。

journal.window.map.entry.reported.visit = { $slot1 }{ $slot2 }{ $device }が報告した訪問

journal.window.map.entry.stay.within.inside.place = これらの位置の読み取りは、誤差を含めてすべて中心から{ $margin }以内にあり、その範囲はすべて{ $place }の中にあります。

journal.window.map.entry.stay.within.near.place = { $place }は{ $distance }先にあり、これらの位置の読み取りは誤差を含めてすべて中心から{ $margin }以内にあります。

journal.window.map.entry.stay.within.near.place.category = { $place }（{ $category }）は{ $distance }先にあり、これらの位置の読み取りは誤差を含めてすべて中心から{ $margin }以内にあります。

journal.window.map.entry.stay.precise.within.reason = { $quantity ->
   *[other] この滞在に含まれる正確な位置の読み取りは{ $count }件です。ジャーナルは、最初の位置から{ $distance }以内に5分以上とどまった読み取りから滞在を算出し、その最初と最後の時刻を滞在の開始と終了にします。
}

journal.window.map.entry.stay.recorded.device = { $device }からの位置の読み取りをもとに、ジャーナルが算出した滞在

journal.window.map.entry.stay.within = これらの位置の読み取りは、誤差を含めてすべて{ $area }の中にあります。

journal.window.map.entry.time.arrival = 到着:{ $slot1 }{ $time }

journal.window.map.entry.time.departure = 出発:{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = 到着時刻は不明

journal.window.map.entry.time.missing.departure = 出発時刻の報告なし

journal.window.map.entry.transcripts.segments = { $quantity ->
   *[other] 記憶画面で開く: 区間{ $count }個
}

journal.window.map.entry.visit.within.inside.place = お使いのデバイスが示した位置の誤差は{ $margin }以内で、その範囲はすべて{ $place }の中にあります。

journal.window.map.entry.visit.within.near.place = { $place }は{ $distance }先にあり、お使いのデバイスが示した位置の誤差は{ $margin }以内です。

journal.window.map.entry.visit.within.near.place.category = { $place }（{ $category }）は{ $distance }先にあり、お使いのデバイスが示した位置の誤差は{ $margin }以内です。

journal.window.map.entry.visit.within.too.wide = お使いのデバイスが示した位置の誤差は{ $margin }以内で、建物や近くの場所を特定するには広すぎます。

journal.window.map.entry.visit.within = お使いのデバイスの位置は、誤差の範囲を含めて{ $area }の中にあります。

journal.window.map.field.label.call.it = 呼び方

journal.window.map.field.label.hide.this.place = この場所を非表示にする

journal.window.map.field.label.name = 名前

journal.window.map.heading.couldn.t.open.this.day.s = この日の位置情報を開けませんでした。

journal.window.map.heading.no.location.in.your.journal.yet = ジャーナルにはまだ位置情報がありません

journal.window.map.heading.no.location.kept.for.this.day = この日の位置情報は保管されていません

journal.window.map.label.about.distance = 約{ $distance }

journal.window.map.leaflet.zoom.in = 拡大

journal.window.map.leaflet.zoom.out = 縮小

journal.window.map.link.label.next.month = 次の月

journal.window.map.link.label.open.in.transcripts = 記憶画面で開く

journal.window.map.link.label.open.the.day = この日を開く

journal.window.map.link.label.place = 場所

journal.window.map.link.label.places = 場所

journal.window.map.link.label.previous.month = 前の月

journal.window.map.link.label.the.day = この日

journal.window.map.link.label.the.week.after = 次の週

journal.window.map.link.label.the.week.before = 前の週

journal.window.map.link.label.this.month = この月

journal.window.map.link.label.this.week = この週

journal.window.map.month.area.around = { $slot1 }{ $name }周辺

journal.window.map.month.area.clipped = { $month }に含まれる部分のみを集計します。

journal.window.map.month.area.days.in.month = { $quantity ->
   *[other] この月で{ $count }日
}

journal.window.map.month.area.days.ratio = { $days_in_month }日中{ $days_with_stops }日

journal.window.map.month.area.days.show.all = { $quantity ->
   *[other] 全{ $count }日を表示
}

journal.window.map.month.area.distance.first = { $direction ->
   *[east] 一覧の最初のエリアから東に{ $distance }
    [north-east] 一覧の最初のエリアから北東に{ $distance }
    [north] 一覧の最初のエリアから北に{ $distance }
    [north-west] 一覧の最初のエリアから北西に{ $distance }
    [west] 一覧の最初のエリアから西に{ $distance }
    [south-west] 一覧の最初のエリアから南西に{ $distance }
    [south] 一覧の最初のエリアから南に{ $distance }
    [south-east] 一覧の最初のエリアから南東に{ $distance }
}

journal.window.map.month.area.distance.month = { $direction ->
   *[east] いちばん日数が多いエリアから東に{ $distance }
    [north-east] いちばん日数が多いエリアから北東に{ $distance }
    [north] いちばん日数が多いエリアから北に{ $distance }
    [north-west] いちばん日数が多いエリアから北西に{ $distance }
    [west] いちばん日数が多いエリアから西に{ $distance }
    [south-west] いちばん日数が多いエリアから南西に{ $distance }
    [south] いちばん日数が多いエリアから南に{ $distance }
    [south-east] いちばん日数が多いエリアから南東に{ $distance }
}

journal.window.map.month.area.distance.trip = { $direction ->
   *[east] この旅行でいちばん日数が多いエリアから東に{ $distance }
    [north-east] この旅行でいちばん日数が多いエリアから北東に{ $distance }
    [north] この旅行でいちばん日数が多いエリアから北に{ $distance }
    [north-west] この旅行でいちばん日数が多いエリアから北西に{ $distance }
    [west] この旅行でいちばん日数が多いエリアから西に{ $distance }
    [south-west] この旅行でいちばん日数が多いエリアから南西に{ $distance }
    [south] この旅行でいちばん日数が多いエリアから南に{ $distance }
    [south-east] この旅行でいちばん日数が多いエリアから南東に{ $distance }
}

journal.window.map.month.area.live.days = { $quantity ->
   *[other] { $name }、この月で{ $count }日
}

journal.window.map.month.area.open.stops = { $quantity ->
   *[other] 訪問{ $count }件は到着時刻または出発時刻が欠けているため、時間数と宿泊数には含まれません。日数には含まれます。
}

journal.window.map.month.area.size = 幅{ $size }のエリア

journal.window.map.month.areas.list.region = { $quantity ->
   *[other] エリア{ $count }か所（{ $area }）を、日数が多い順に表示します。
}

journal.window.map.month.areas.list.region.home = { $quantity ->
   *[other] エリア{ $count }か所（{ $area }周辺）を、日数が多い順に表示します。
}

journal.window.map.month.areas.list.region.shared = { $quantity ->
   *[other] エリア{ $count }か所（{ $area }、すべて{ $region }内）を、日数が多い順に表示します。
}

journal.window.map.month.areas.list.region.shared.home = { $quantity ->
   *[other] エリア{ $count }か所（{ $area }周辺、すべて{ $region }内）を、日数が多い順に表示します。
}

journal.window.map.month.areas.list.trip = { $quantity ->
   *[other] { $date }の旅行のエリア{ $count }か所を、日数が多い順に表示します。
}

journal.window.map.month.areas.list.trip.shared = { $quantity ->
   *[other] { $date }の旅行のエリア{ $count }か所（すべて{ $region }内）を、日数が多い順に表示します。
}

journal.window.map.month.areas.live.zoom = { $quantity ->
   *[other] エリア{ $count }か所を拡大表示しました
}

journal.window.map.month.areas.outlined = { $quantity ->
   *[other] エリア{ $count }か所を輪郭表示
}

journal.window.map.month.areas.outside.show.all = { $quantity ->
   *[other] 地図の外にエリア{ $count }か所 · すべて表示
}

journal.window.map.month.areas.show.all = { $quantity ->
   *[other] 全{ $count }か所のエリアを表示
}

journal.window.map.month.choice.trip.dates = 旅行（{ $date }）

journal.window.map.month.day.location.none = { $slot1 }{ $date }の位置情報がジャーナルにありません。位置情報が一時停止またはオフになっていたか、スマートフォンがジャーナルに接続できなかった可能性があります。どちらなのかはジャーナルにはわかりません。

journal.window.map.month.day.stay.readings = { $quantity ->
   *[other] ジャーナルが算出した滞在（お使いのスマートフォンの位置の読み取り{ $count }件）
}

journal.window.map.month.days.show.fewer = 表示する日数を減らす

journal.window.map.month.explanation.midnight = { $slot1 }{ $slot2 }{ $slot3 }{ $slot4 }{ $slot5 }{ $month }に含まれる時間のみを集計します。{ $previous }{ $day }日に始まった訪問は、0時から集計されます。

journal.window.map.month.heading = { $slot1 }{ $year }年{ $month }

journal.window.map.month.live.areas.all = すべてのエリアを表示しています

journal.window.map.month.live.choice.none = 選択なし

journal.window.map.month.live.fit = 地図を表示範囲に合わせました

journal.window.map.month.live.showing.choice = 表示中:{ $slot1 }{ $name }

journal.window.map.month.live.showing.home = 表示中: { $area }周辺

journal.window.map.month.live.zoomed.in = 拡大しました

journal.window.map.month.live.zoomed.out = 縮小しました

journal.window.map.month.location.gaps = { $quantity ->
   *[other] 位置情報が保管されていない日が{ $count }日あります。
}

journal.window.map.month.map.area.summary = { $shaded_quantity ->
   *[other] { $area }の地図: 網掛けのエリア{ $shaded_areas }か所（幅{ $size }）。同じエリアは「この月のエリア」に一覧表示されます。
}

journal.window.map.month.map.area.summary.home = { $shaded_quantity ->
   *[other] { $area }周辺の地図: 網掛けのエリア{ $shaded_areas }か所（幅{ $size }）。同じエリアは「この月のエリア」に一覧表示されます。
}

journal.window.map.month.map.group.summary = { $shaded_quantity ->
   *[other] { $area_quantity ->
       *[other] { $area }の地図: 網掛けのエリア{ $shaded_areas }か所（幅{ $size }）。「この月のエリア」に一覧表示されているエリア{ $areas }か所を含みます。
    }
}

journal.window.map.month.map.group.summary.home = { $shaded_quantity ->
   *[other] { $area_quantity ->
       *[other] { $area }周辺の地図: 網掛けのエリア{ $shaded_areas }か所（幅{ $size }）。「この月のエリア」に一覧表示されているエリア{ $areas }か所を含みます。
    }
}

journal.window.map.month.map.nothing.drawn = ここには何も描かれていません

journal.window.map.month.readings.undrawn = { $quantity ->
   *[other] 未描画: 位置の読み取り{ $count }件。
}

journal.window.map.month.stops.calendar = { $stops_quantity ->
   *[other] { $days_in_month }日中{ $days_with_stops }日に立ち寄り先あり
}

journal.window.map.month.stops.glance = { $stops_quantity ->
   *[other] { $days_in_month }日中{ $days_with_stops }日に立ち寄り先があります。
}

journal.window.map.month.stops.glance.home.days = { $stops_quantity ->
   *[other] { $days_in_month }日中{ $days_with_stops }日に立ち寄り先があります: { $home_area }周辺で{ $home_days }日。
}

journal.window.map.month.stops.glance.trips.far.days = { $trip_quantity ->
   *[other] { $stops_quantity ->
       *[other] { $days_in_month }日中{ $days_with_stops }日に立ち寄り先があります: { $home_area }周辺で{ $home_days }日、{ $distance }より遠い場所への旅行が{ $trips }回。
    }
}

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
   *[other] 非表示にした場所{ $count }か所
}

journal.window.map.month.stops.undrawn.over.margin = { $quantity ->
   *[other] 誤差の範囲が{ $margin }を超えるか報告のない立ち寄り先{ $count }か所
}

journal.window.map.month.strip.faded.bar = 端に向かって薄くなるバーは、到着時刻または出発時刻が欠けています。

journal.window.map.month.strip.visits.and.stays = 塗りつぶされたバーは、報告された立ち寄り先を示します。枠線のバーは、ジャーナルが算出した滞在を示します。

journal.window.map.month.time.all.day = 終日

journal.window.map.month.time.from = 開始:{ $slot1 }{ $time }

journal.window.map.month.time.until = 終了:{ $slot1 }{ $time }

journal.window.map.month.zoom.notice = 拡大表示中です。

journal.window.map.months.label.april = 4月

journal.window.map.months.label.august = 8月

journal.window.map.months.label.december = 12月

journal.window.map.months.label.february = 2月

journal.window.map.months.label.january = 1月

journal.window.map.months.label.july = 7月

journal.window.map.months.label.june = 6月

journal.window.map.months.label.march = 3月

journal.window.map.months.label.may = 5月

journal.window.map.months.label.november = 11月

journal.window.map.months.label.october = 10月

journal.window.map.months.label.september = 9月

journal.window.map.navigation.go.day = { $date }へ移動

journal.window.map.navigation.go.month = { $year }年{ $month }へ移動

journal.window.map.option.label.home = 自宅

journal.window.map.option.label.nothing = なし

journal.window.map.option.label.work = 職場

journal.window.map.place.named.link = 「{ $name }」と名付けた場所

journal.window.map.place.named.reason = この場所に「{ $name }」と名付けました。

journal.window.map.place.recorded.range = { $first }～{ $last }

journal.window.map.place.recorded.range.today = { $first }～今日

journal.window.map.place.stays.show.more = さらに表示（残り{ $remaining }件）

journal.window.map.place.visibility.hidden = · 非表示

journal.window.map.response.accuracy.busy = 位置の精度はすでにダウンロード中です。

journal.window.map.response.accuracy.busy.detail = ダウンロードが実行中です

journal.window.map.response.accuracy.download.failed = 位置の精度をダウンロードできませんでした。

journal.window.map.response.accuracy.not.offered = このバージョンのジャーナルには、位置の精度のダウンロードはありません。

journal.window.map.response.accuracy.not.offered.detail = 提供されていません

journal.window.map.response.accuracy.remove.failed = 位置精度パックを削除できませんでした。

journal.window.map.response.area.unavailable = ジャーナルに付属する地名を読み取れませんでした。

journal.window.map.response.day.invalid = その日は使えませんでした。

journal.window.map.response.day.invalid.detail = 日付が見つかりません

journal.window.map.response.edit.alias = { $slot1 }は{ $slot2 }、{ $slot3 }、または{ $slot4 }である必要があります

journal.window.map.response.edit.body = リクエスト本文は{ $slot1 }オブジェクトである必要があります

journal.window.map.response.edit.failed = その変更を保存できませんでした。

journal.window.map.response.edit.hidden = { $slot1 }は{ $slot2 }または{ $slot3 }である必要があります

journal.window.map.response.edit.invalid = その変更は使えませんでした。

journal.window.map.response.edit.name = { $slot1 }は文字列または{ $slot2 }である必要があります

journal.window.map.response.month.invalid = その月は使えませんでした。

journal.window.map.response.month.invalid.detail = 月は{ $slot1 }形式である必要があります

journal.window.map.response.place.unknown = その場所はジャーナルにありません。

journal.window.map.response.place.unknown.detail = 場所が見つかりません

journal.window.map.section.heading.areas.this.month = この月のエリア

journal.window.map.section.heading.day.by.day = 日ごと

journal.window.map.section.heading.deleting.any.of.this = この情報の削除

journal.window.map.section.heading.edit.this.place = この場所の編集

journal.window.map.section.heading.location.accuracy = 位置の精度

journal.window.map.section.heading.the.day.in.order = この日の流れ（時間順）

journal.window.map.section.heading.the.map = 地図

journal.window.map.section.heading.the.month.at.a.glance = この月の概要

journal.window.map.section.heading.visits.and.stays.here = ここでの訪問と滞在

journal.window.map.status.text.couldn.t.open.this.month.s = この月の位置情報を開けませんでした。

journal.window.map.text.loading = 読み込んでいます…

journal.window.map.text.loading.this.day.s.location = この日の位置情報を読み込んでいます…

journal.window.map.text.loading.your.journal.s.location = ジャーナルの位置情報を読み込んでいます…

journal.window.map.time.since = { $start }から

journal.window.map.time.since.day = { $start }から

journal.window.map.time.until = { $end }まで

journal.window.map.time.until.day = { $end }まで

journal.window.map.visible.text.a.hidden.place.is.off.the = 非表示にした場所は地図に出ません。ジャーナルが日ごとの居場所について書く内容には、検索結果でも、接続したエージェント向けの情報でも、アクティビティでも、その場所を含めません。新しく作る1日のまとめにも含めません。

journal.window.map.visible.text.a.night.counts = 訪問または滞在が{ $from }～{ $to }の間に2時間以上重なると、1泊として数えられます。

journal.window.map.visible.text.a.place.is.a.spot.your = 場所とは、2つの異なる日付にスマートフォンが訪問を報告したか滞在があった地点のうち、1つの場所とみなせるほど近いものを指します。おおよその位置からは場所は作られません。

journal.window.map.visible.text.a.place.lasts.as.long.as = 場所は、元になった区間がある間だけ残ります。記憶画面でそれらの区間を削除すると、場所とその名前も削除されます。

journal.window.map.visible.text.a.place.starts.from.visits.within = 場所は、2つ以上の日付にあり、互いに{ $near }以内で、ほかのどの場所からも{ $apart }を超える距離にある訪問または滞在から始まります。その後、その場所から{ $near }以内のものはそこに加わります。誤差の範囲が{ $near }を超える滞在または訪問から場所が作られたり、場所に加わったりすることはありません。

journal.window.map.visible.text.a.place.you.hid.isn.t = 非表示にした場所は描画されません。その場所への訪問は、引き続き各日のリストに表示されます。

journal.window.map.visible.text.a.stay.is.worked.out.within = 滞在は、前後の間隔が5分以下で、最初の位置から{ $distance }以内に5分間以上とどまった正確な位置の読み取りから算出されます。おおよその位置の読み取りから滞在は作られません。開始時刻と終了時刻は、最初と最後の読み取りの時刻です。

journal.window.map.visible.text.a.stop.at.one.of.your.places = 自分の場所での立ち寄り先は、その場所の位置に描画されるため、1つの場所が2つのエリアに分かれることはありません。誤差の範囲が報告されていない、または{ $margin }を超える立ち寄り先は描画されません。立ち寄り先どうしの間の時間も描画されません。

journal.window.map.visible.text.also.in.this.area = このエリア内のほかの場所

journal.window.map.visible.text.checking.location.accuracy.before.using.it = 使用前に位置の精度を確認しています。ジャーナルは引き続き使えます。

journal.window.map.visible.text.days.here = ここでの日数

journal.window.map.visible.text.days.with.a.stop = 立ち寄り先のある日数

journal.window.map.visible.text.each.area.is.about.across = 各エリアは幅約{ $distance }です。報告された立ち寄り先と、ジャーナルが算出した滞在があればそれも含みます。

journal.window.map.visible.text.every.record.above.opens.in.transcripts = 上の各項目は記憶画面で開けます。ほかの項目と同じように区間を削除できます。削除した区間は地図画面と検索から消えます。

journal.window.map.visible.text.filled.bars.are.visits.your.phone = 塗りつぶされたバーは、報告された立ち寄り先を示します。枠線のバーは、ジャーナルが算出した滞在を示します。日を選ぶと、その日の位置の読み取りを確認できます。

journal.window.map.visible.text.for.readings.the.times.are.the = 位置の読み取りの場合、時刻はその行の最初と最後の読み取りの時刻です。そこにどれくらいいたかを示すものではありません。

journal.window.map.visible.text.hidden = 非表示

journal.window.map.visible.text.hours.are.shown.for.one.area = 時間数は一度に1つのエリアについてのみ表示され、開始時刻と終了時刻の両方がわかっている時間だけが対象です。2つの報告で同じ時間帯が2つのエリアにまたがる場合があるため、エリアをまたいで合算しません。

journal.window.map.visible.text.hours.with.both.ends.known = 開始と終了の両方がわかっている時間数

journal.window.map.visible.text.location.accuracy.is.on = 位置の精度はオンです。

journal.window.map.visible.text.location.accuracy.is.unavailable = 位置の精度は利用できません。

journal.window.map.visible.text.location.may.have.been.paused.or = 位置情報が一時停止またはオフになっていたか、スマートフォンがジャーナルに接続できなかった可能性があります。どちらなのかはジャーナルにはわかりません。

journal.window.map.visible.text.location.was.kept.this.day.but = この日の位置情報は保管されていますが、立ち寄り先はありません。

journal.window.map.visible.text.named.features.only.streets.not.shown = 名前付きの地物のみ。道路は表示されません。

journal.window.map.visible.text.nights = 宿泊数

journal.window.map.visible.text.no.location.kept.for.this.day = この日の位置情報は保管されていません。

journal.window.map.visible.text.no.location.kept.for.this.month = この月の位置情報は保管されていません。

journal.window.map.visible.text.no.places.yet = まだ場所はありません。

journal.window.map.visible.text.no.stops.to.draw.this.month = この月に描画できる立ち寄り先はありません。

journal.window.map.visible.text.not.drawn.here = ここに描かれていないもの:

journal.window.map.visible.text.nothing.drawn.here = · ここには何も描かれていません

journal.window.map.visible.text.on.the.map.a.run.of = 地図上では、連続した正確な位置の読み取りは、1日が移動ルートとして読まれないように中間の読み取り地点に1つの点として表示されます。リストにはすべての位置の読み取りが載っています。

journal.window.map.visible.text.one.stop.one.row = 複数のデバイスが同じ立ち寄り先にあった場合、1行にまとめられます。そのときにそこで取得した読み取りも一緒に数えられます。

journal.window.map.visible.text.saved = 保存しました。

journal.window.map.visible.text.shades.run.from.day.lightest.through = 5段階の色の濃さは、ここに立ち寄った日数を示します。範囲は、1日、2～3日、4～7日、8～14日、15日以上です。

journal.window.map.visible.text.show.fewer = 表示を減らす

journal.window.map.visible.text.stops = 立ち寄り先

journal.window.map.visible.text.stops.in.order = 立ち寄り先（時間順）

journal.window.map.visible.text.that.change.couldn.t.be.saved = その変更を保存できませんでした。

journal.window.map.visible.text.the.shade.counts.days.not.hours = 色の濃さは時間数ではなく日数で決まります。報告が何件あっても1つのエリアで1日は1回と数えられ、到着時刻や出発時刻がわからない訪問もその1日として数えられます。

journal.window.map.visible.text.the.stops.your.journal.holds.for = この月についてジャーナルが保管している立ち寄り先です。各エリアは立ち寄り先のある日数に応じて色分けされています。

journal.window.map.visible.text.there.s.no.street.map.a = 道路地図はありません。道路地図は地図サービスから少しずつ読み込まれるため、該当部分を取得するとそのサービスに行った場所が伝わってしまいます。

journal.window.map.visible.text.there.s.no.street.map.the = 道路地図はありません。表示される名前はジャーナルに付属していたものかダウンロードしたものだけで、どの地図サービスにも問い合わせません。

journal.window.map.visible.text.to.remove.a.visit.or.stay = 訪問または滞在を削除するには、その日を開いて記憶画面で項目を削除してください。場所は、そこへの訪問または滞在がある間だけ残ります。

journal.window.map.visible.text.what.you.call.a.place.a = 場所に付けた呼び方（名前、自宅、職場）は、検索やジャーナル自身の思考で使われ、ジャーナル全体の文字起こしを見られるエージェントも読めます。

journal.window.map.visible.text.where = 場所

journal.window.map.visible.text.where.starts.around.the.area.within = 「場所」は、立ち寄った日がいちばん多いエリアの周辺（そこから{ $distance }以内のすべての立ち寄り先）から始まります。それより遠い立ち寄り先がある連続した日は、日付で名付けられた旅行になります。

journal.window.map.visible.text.with.location.accuracy.a.visit.can = 位置の精度を使うと、スマートフォンの誤差の範囲内にある場所を「付近」として訪問に表示できます。すべての項目に、その表記になった理由が添えられます。

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = 位置の精度を使うと、スマートフォンの誤差の範囲全体がある場所の輪郭の内側にあるときは「場所:」、誤差の範囲内にある場所は「付近」と訪問に表示できます。「内」は、誤差の範囲全体が地区や町などの広い輪郭の内側にあることを意味します。すべての項目に、その表記になった理由が添えられます。

journal.window.map.visible.text.without.it.a.visit.is.named = 位置の精度がない場合、訪問には近くの町の名前が付きます。

journal.window.map.visible.text.without.location.accuracy.each.reading.is = 位置の精度がない場合、各位置の読み取りにはそのエリアを最もよく表す町の名前が付きます。必ずしも実際にいた町ではないため、「付近」と表示されます。

journal.window.map.visible.text.you.can.name.a.place.hiding.within = 場所に名前を付けたり、自宅や職場として指定したり、非表示にしたりできます。非表示にすると、その場所から{ $distance }以内のすべてが地図に出なくなり、各日にどこにいたかについてジャーナルが作成する内容からも除外されます。ここの日別リストには引き続き表示されます。

journal.window.map.visible.text.your.journal.couldn.t.read.the = ジャーナルは、保管されているこの日の位置情報を読み取れませんでした。

journal.window.map.visible.text.your.journal.draws.this.from.the = ジャーナルは、スマートフォンが送信した位置の読み取りと、ジャーナルに付属していたかダウンロードした名前をもとに描画しています。どの地図サービスにも問い合わせません。

journal.window.map.visible.text.your.phone.often.reports.an.arrival = スマートフォンは多くの場合、最初に到着を報告し、あとから訪問全体を報告します。これら2つの報告は1件の訪問です。

journal.window.map.week.heading = { $slot1 }{ $date }の週

journal.window.map.week.readings.without.stops = { $quantity ->
   *[other] 位置の読み取り{ $count }件、訪問や滞在なし
}

journal.window.map.window.explanation.a.place.in.your.journal = ジャーナル内の場所

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = ジャーナルが読み取れなかった区間

journal.window.map.window.explanation.a.stay.your.journal.worked.out = ジャーナルが算出した滞在

journal.window.map.window.explanation.a.visit.your.device.reported = お使いのデバイスが報告した訪問

journal.window.map.window.explanation.a.visit.your.phone.reported = お使いのスマートフォンが報告した訪問

journal.window.map.window.explanation.approximate.location.each.reading.is.only = おおよその位置: 各位置の読み取りの精度は数キロメートル程度です。町の名前はわかりますが、建物まではわかりません。

journal.window.map.window.explanation.approximate.location.miles = おおよその位置: 各位置の読み取りの精度は数マイル程度です。町の名前はわかりますが、建物まではわかりません。

journal.window.map.window.explanation.choose.a.day.in.the.calendar = カレンダーで日を選んでください。

journal.window.map.window.explanation.choose.an.area.on.the.map = 地図またはリストからエリアを選ぶか、カレンダーで日を選んでください。

journal.window.map.window.explanation.each.bar.is.a.visit.your = 各バーは、報告された立ち寄り先を示します。

journal.window.map.window.explanation.from.a.checkin = チェックインから

journal.window.map.window.explanation.from.a.photo = 写真から

journal.window.map.window.explanation.hidden.from.the.map = 地図で非表示

journal.window.map.window.explanation.in.the.chosen.area = 選択したエリア内

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = 位置の精度をダウンロードできませんでした。しばらくしてから、もう一度お試しください。

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = 位置の精度をジャーナルのフォルダに保存できませんでした。

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = 位置の精度がファイルチェックに通りませんでした。使用する前に、もう一度ダウンロードしてください。

journal.window.map.window.explanation.location.comes.from.the.solstone.app = 位置情報は、スマートフォンのsolstoneアプリでオンにすると使えるようになります。solstoneアプリが受け取った位置情報はジャーナルに入り、日別でここに表示されます。

journal.window.map.window.explanation.location.couldn.t.be.read = 位置情報を読み取れませんでした

journal.window.map.window.explanation.map.fitted.to.these.areas = これらのエリアに地図を合わせました

journal.window.map.window.explanation.margin.of.error.over.or = 誤差の範囲が{ $margin }超または未報告

journal.window.map.window.explanation.no.named.town.nearby = 近くに名前の付いた町がありません

journal.window.map.window.explanation.open.it.in.transcripts.to.see = 記憶画面で開いて表示または削除

journal.window.map.window.explanation.the.area.with.the.most.days = いちばん日数が多いエリア

journal.window.map.window.explanation.this.trip.s.busiest.area = この旅行でいちばん日数が多いエリア

journal.window.map.window.explanation.this.version.of.your.journal.has = このバージョンのジャーナルには、位置の精度のダウンロードはありません。

journal.window.map.window.explanation.tied.for.the.most.days = 最多日数で並んでいるエリア

journal.window.map.window.explanation.where.two.reports.cover.the.same = 2つの報告が同じ時間帯をカバーしている場合、時間数では1回だけ数えます。

journal.window.map.window.explanation.your.journal.couldn.t.read.part = ジャーナルはこの日の位置情報の一部を読み取れませんでした。

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = スマートウォッチからはおおよその位置しか得られないため、読み取りでは建物ではなく町の名前が表示されます。

journal.window.oauth.callback.failure = サインインが完了しませんでした。ジャーナルに戻って、もう一度お試しください

journal.window.oauth.callback.success = サインインしました。このタブを閉じてジャーナルに戻れます

journal.window.oauth.cancel.after.code = 接続をやめる場合は、このタブを閉じてください。何も接続されておらず、このコードはもう使えません。

journal.window.oauth.cancel.before.code = 心当たりがない場合は、このタブを閉じてください。何も接続されておらず、このコードは未使用のままです。

journal.window.oauth.cancel.reconnect = 接続の変更をやめる場合は、このタブを閉じてください。何も変更されておらず、このコードはもう使えません。

journal.window.oauth.closed.continue = コードで続ける

journal.window.oauth.closed.heading = 先にペアリングコードを作成してください。

journal.window.oauth.closed.instructions = ジャーナルがエージェントの接続を許可するのは、1回限りのペアリングコードが有効な間だけです。

journal.window.oauth.closed.open.app = solstoneアプリを開く

journal.window.oauth.closed.step.one = ジャーナルを開き、エージェント › エージェントを接続に移動します。

journal.window.oauth.closed.step.three = このタブに戻り、「コードで続ける」を選択します。

journal.window.oauth.closed.step.two = エージェントを選んでペアリングコードを取得します。

journal.window.oauth.code.explanation = ジャーナルの前でコードを読めることが、本人であることの証明になります。パスワードもサインインも不要です。

journal.window.oauth.code.heading = ペアリングコード

journal.window.oauth.code.label = ジャーナルのエージェント › エージェントを接続に表示されているコードを入力してください

journal.window.oauth.code.matched = コードが一致しました

journal.window.oauth.code.placeholder = XXXX XXXX

journal.window.oauth.connect.button = { $client_name }を接続

journal.window.oauth.connect.heading = { $client_name }がジャーナルへの接続を求めています。

journal.window.oauth.connect.return = 完了すると、{ $return_host }に戻ります。

journal.window.oauth.connect.return.and.scope = 完了すると、{ $return_host }に戻ります。接続先のエージェントは自分のメモを保存し、もう一度見つけられます。ほかのジャーナルデータの読み取りは、選択した範囲内にとどまります。

journal.window.oauth.connect.with.everyday = ふだん使いのアクセス許可で{ $client_name }を接続

journal.window.oauth.connect.with.everything = すべてのアクセス許可で{ $client_name }を接続

journal.window.oauth.error.agent.code = このコードは、対象のエージェントではもう使えません。エージェント画面で新しいコードを作成し、エージェントからもう一度接続してください。

journal.window.oauth.error.attempts = このリクエストでコードの入力ミスが多すぎます。エージェントからもう一度接続してください。

journal.window.oauth.error.code = このペアリングコードはもう使えません。エージェント画面で新しいコードを作成し、エージェントからもう一度接続してください。

journal.window.oauth.error.expired = このリクエストは期限切れか、もう有効ではありません。コードが有効でない場合はエージェント画面で新しいコードを作成し、エージェントからもう一度接続してください。

journal.window.oauth.error.facets = 選択した分野を検証できませんでした。ジャーナルに戻って、もう一度お試しください

journal.window.oauth.error.form.size = 許可のリクエストがサイズ上限を超えています

journal.window.oauth.error.locked = コードの入力ミスが多すぎました。エージェント画面で新しいコードを作成し、エージェントからもう一度接続してください。

journal.window.oauth.error.locked.heading = このペアリングコードはロックされています。

journal.window.oauth.error.no.code = 有効なペアリングコードがありません。エージェント画面で作成し、エージェントからもう一度接続してください。

journal.window.oauth.error.start = 許可のリクエストを開始できませんでした

journal.window.oauth.error.unavailable = 許可機能は一時的に利用できません

journal.window.oauth.facets.all.detail = ジャーナル全体（未分類の項目と、あとから追加する分野を含む）が対象です。特定の分野だけに制限するにはチェックを外してください。

journal.window.oauth.facets.choose.for = { $client_name }に見せる分野を選んでください

journal.window.oauth.facets.empty = ジャーナルにはまだ分野がありません。

journal.window.oauth.facets.empty.hint = ジャーナルにはまだ分野がありません。分野を作成するまで、「ジャーナルのすべての分野」にチェックを入れたままにしてください。

journal.window.oauth.preset.custom = カスタム

journal.window.oauth.preset.everyday = ふだん使い

journal.window.oauth.preset.everything = すべて

journal.window.oauth.preset.label = アクセスレベル

journal.window.oauth.receipt.band.everyday = ふだん使いのコンテキスト

journal.window.oauth.receipt.band.extras = 追加オプション

journal.window.oauth.receipt.band.sensitive = 個人的でセンシティブな内容

journal.window.oauth.receipt.can.save = 保存できるもの

journal.window.oauth.receipt.extra.audio = 音声クリップ

journal.window.oauth.receipt.extra.cycle = 月経周期と妊娠

journal.window.oauth.receipt.extra.screenshots = スクリーンショット

journal.window.oauth.receipt.facets.all = ジャーナルのすべての分野

journal.window.oauth.receipt.facets.note = ジャーナル全体（未分類の項目と、あとから追加する分野を含む）が対象です

journal.window.oauth.receipt.kinds = 種類

journal.window.oauth.receipt.kinds.count.all = { $total }種類すべてを含む

journal.window.oauth.receipt.kinds.count.partial = { $total }種類中{ $included }種類を含む · { $excluded }種類を除外

journal.window.oauth.receipt.own.notes = エージェント自身のメモ

journal.window.oauth.receipt.sr.included = 含む:

journal.window.oauth.receipt.sr.not.included = 含めない:

journal.window.oauth.receipt.status.included = 含む

journal.window.oauth.receipt.status.left.out = 除外

journal.window.oauth.receipt.status.partial = { $total }種類中{ $included }種類を含む

journal.window.oauth.receipt.tiles.note = 提案はタイル画面で確認待ちになります

journal.window.oauth.reconnect.body = コードが一致しました。ジャーナルでこのエージェント用に作成したコードなので、再び{ $agent_name }として接続します。

journal.window.oauth.reconnect.body.live = コードが一致しました。ジャーナルでこのエージェント用に作成したコードなので、再び{ $agent_name }として接続します。現在接続中のものは使えなくなります。

journal.window.oauth.reconnect.body.live.memories = { $quantity ->
   *[other] コードが一致しました。ジャーナルでこのエージェント用に作成したコードなので、再び{ $agent_name }として接続し、記憶{ $memory_count }件をもう一度見つけられます。現在接続中のものは使えなくなります。
}

journal.window.oauth.reconnect.body.memories = { $quantity ->
   *[other] コードが一致しました。ジャーナルでこのエージェント用に作成したコードなので、再び{ $agent_name }として接続し、記憶{ $memory_count }件をもう一度見つけられます。
}

journal.window.oauth.reconnect.button = { $agent_name }をもう一度接続

journal.window.oauth.reconnect.current.access = 現在のアクセス許可

journal.window.oauth.reconnect.edit.action = 権限を編集

journal.window.oauth.reconnect.edit.heading = { $agent_name }に見せる範囲を変更

journal.window.oauth.reconnect.edit.heading.all = { $agent_name }の権限を変更

journal.window.oauth.reconnect.heading = { $agent_name }をもう一度接続しますか？

journal.window.oauth.reconnect.scope = { $agent_name }に見せる範囲を選んでください。

journal.window.oauth.reconnect.scope.live = { $agent_name }に現在見せている範囲です。見せる範囲はここか、あとからエージェント画面で変更できます。

journal.window.oauth.scope.choose.detail = { $client_name }は自分のメモを保存できます。それ以外はすべて、選択した範囲内にとどまります。

journal.window.oauth.scope.choose.heading = { $client_name }を接続しますか？

journal.window.oauth.scope.facets = 選んだ分野のみ

journal.window.oauth.scope.heading = { $client_name }に見せる範囲

journal.window.oauth.scope.kinds = データの種類

journal.window.oauth.scope.required.after.code = 「ジャーナルのすべての分野」にチェックを入れたままにするか、分野を1個以上選び、データの種類も1種類以上選んでください。

journal.window.oauth.scope.required.after.code.tiles = データの種類を1種類以上選ぶか、タイルの読み取りと提案を選んでください。データの種類を選ぶ場合は、「ジャーナルのすべての分野」にチェックを入れたままにするか、分野を1個以上選んでください。

journal.window.oauth.scope.required.before.code = ジャーナル全体か選んだ分野のみを選び、データの種類も1種類以上選んでください。コードはまだ使われていないので、下でもう一度入力してください。

journal.window.oauth.scope.whole = ジャーナル全体

journal.window.oauth.scope.whole.detail = ジャーナルに今あるものすべてと、あとから追加されるものすべて（あとから作る分野を含む）です。

journal.window.oauth.step.one = ステップ1/2

journal.window.oauth.step.two = ステップ2/2

journal.window.oauth.step.two.reconnect = ステップ2/2 · 再接続

journal.window.oauth.wrong.code = コードが一致しませんでした。もう一度入力するか、エージェント画面で新しいコードを作成して、エージェントからもう一度接続してください。

journal.window.search.agent.action = 操作ログ

journal.window.search.agent.activity = アクティビティ

journal.window.search.agent.audio = 音声

journal.window.search.agent.audio.transcript = 音声の文字起こし

journal.window.search.agent.body = からだのデータ

journal.window.search.agent.brief = まとめ

journal.window.search.agent.browser = ブラウザ

journal.window.search.agent.calendar = カレンダー

journal.window.search.agent.conversation.transcript = 会話の文字起こし

journal.window.search.agent.describe = 説明

journal.window.search.agent.desktop.activity = デスクトップのアクティビティ

journal.window.search.agent.document.transcript = 書類の文字起こし

journal.window.search.agent.documents = 書類

journal.window.search.agent.entity.attached = メモ

journal.window.search.agent.entity.detected = メモ

journal.window.search.agent.event = 予定

journal.window.search.agent.event.transcript = 予定の文字起こし

journal.window.search.agent.flow = 流れ

journal.window.search.agent.granola = Granola

journal.window.search.agent.image.transcript = 画像の文字起こし

journal.window.search.agent.import = インポート

journal.window.search.agent.imported = インポート済み

journal.window.search.agent.location = 位置情報

journal.window.search.agent.memory = 記憶

journal.window.search.agent.morning.briefing = 1日のまとめ

journal.window.search.agent.note.transcript = メモの文字起こし

journal.window.search.agent.objects = 検出された物体

journal.window.search.agent.observation = メモ

journal.window.search.agent.possible.names = 名前の候補

journal.window.search.agent.protected.video = 保護された動画

journal.window.search.agent.pulse = 要約

journal.window.search.agent.reflection = 振り返り

journal.window.search.agent.screen = 画面

journal.window.search.agent.screen.text = 画面のテキスト

journal.window.search.agent.screenshot.transcript = スクリーンショットの文字起こし

journal.window.search.agent.sense = 区間の分析

journal.window.search.agent.session.review = セッションの振り返り

journal.window.search.agent.story = ストーリー

journal.window.search.agent.topics = トピック

journal.window.search.banner.absent = ジャーナルはまだ検索の索引を構築していません。

journal.window.search.banner.absent.waiting = { $waiting_quantity ->
   *[other] ジャーナルはまだ検索の索引を構築していません（{ $waiting }件が待機中）。
}

journal.window.search.banner.behind = 検索がジャーナルの最新状態に追いついていないため、一部の結果が古くなっている可能性があります。

journal.window.search.banner.behind.changes = { $changes_quantity ->
   *[other] 検索が{ $changes }件の変更を反映している途中のため、一部の結果がまだ最新でない可能性があります。
}

journal.window.search.banner.build.action = 検索の索引を構築

journal.window.search.banner.failing = 検索の索引に問題があるため、結果が不完全だったり利用できなかったりする可能性があります。

journal.window.search.banner.open.status = 状態を開く

journal.window.search.banner.rebuilding = 検索の索引を構築しています…

journal.window.search.banner.rebuilding.progress = 検索の索引を構築しています…（{ $discovered }件中{ $indexed }件を索引化済み）

journal.window.search.banner.rebuilding.waiting = { $waiting_quantity ->
   *[other] 検索の索引を構築しています…（{ $waiting }件が待機中）
}

journal.window.search.banner.unreadable = 検索の索引を読み取れなかったため、現在検索は利用できません。

journal.window.search.banner.update.action = 今すぐ更新

journal.window.search.banner.update.busy = 更新しています…

journal.window.search.banner.update.failed = 検索の索引の更新を開始できませんでした。もう一度お試しください。

journal.window.search.count.results.across.days = { $match_quantity ->
   *[other] { $day_quantity ->
       *[other] { $day_count }日分で{ $match_count }件一致しました。
    }
}

journal.window.search.count.results.shown.for.day = { $match_quantity ->
   *[other] { $shown_quantity ->
       *[other] この日の一致{ $match_count }件のうち、上位{ $shown_count }件を表示しています。
    }
}

journal.window.search.date.from = 開始日

journal.window.search.date.invalid = 終了日は開始日以降の日付を選んでください。

journal.window.search.date.range = 期間

journal.window.search.date.through = 終了日

journal.window.search.entry.close = 項目を閉じる

journal.window.search.entry.loading = 項目を読み込んでいます…

journal.window.search.entry.open = 続きを読む

journal.window.search.entry.reindexed = 検索後にこのファイルがもう一度索引化されたため、結果と一致しない可能性があります

journal.window.search.entry.stored.record = 保管されている項目

journal.window.search.glow.label = glow

journal.window.search.glow.modality.front = 前面カメラ

journal.window.search.glow.modality.rear = 背面カメラ

journal.window.search.glow.modality.tapped = タップ

journal.window.search.glow.modality.typed = 入力

journal.window.search.glow.open = glowを開く

journal.window.search.heading = ジャーナルを検索

journal.window.search.hit.names = 名前

journal.window.search.link.agents = エージェントで開く

journal.window.search.link.day = その日を開く →

journal.window.search.link.entity = エンティティを開く

journal.window.search.link.map = 地図で開く

journal.window.search.link.transcript = 記憶画面で開く

journal.window.search.link.week = その週を開く →

journal.window.search.message.assistant = アシスタント

journal.window.search.message.everyone = 全員

journal.window.search.message.meta = { $sender }から{ $recipients }へ

journal.window.search.message.meta.subject = { $base } · { $subject }

journal.window.search.message.sender.subject = { $sender } · { $subject }

journal.window.search.message.unknown = 不明

journal.window.search.message.you = 自分

journal.window.search.paging.accessible.name = 検索結果のページ

journal.window.search.paging.day = この日の結果をもっと見る

journal.window.search.paging.first = 最初の結果に戻る

journal.window.search.paging.newer = これより新しい日の結果

journal.window.search.paging.older = これより古い日の結果

journal.window.search.query.label = 単語またはフレーズ

journal.window.search.query.placeholder = 何を探しますか？

journal.window.search.query.submit = 検索

journal.window.search.response.agent.name = エージェント名は空にできず、パスを含めることもできません

journal.window.search.response.date.format = { $slot1 }{ $field }は{ $slot2 }形式である必要があります

journal.window.search.response.date.real = { $slot1 }{ $field }は実在する日付である必要があります

journal.window.search.response.date.reverse = { $slot1 }は{ $slot2 }以下である必要があります

journal.window.search.response.day.format = { $slot1 }は{ $slot2 }形式である必要があります

journal.window.search.response.entry.absent = この項目はもう索引に入っていません。結果を更新するには、もう一度検索してください。

journal.window.search.response.entry.invalid = 無効な項目参照

journal.window.search.response.entry.large = この項目は長すぎて、ここでは表示できません。

journal.window.search.response.file.not.found = そのファイルは利用できません。

journal.window.search.response.file.read.failed = そのファイルは読み取れませんでした。

journal.window.search.response.filter.agent = { $slot1 }{ $name }という名前のエージェントはありません。エージェント:{ $slot2 }{ $available }

journal.window.search.response.filter.facet = { $slot1 }{ $name }という名前の分野はありません。分野:{ $slot2 }{ $available }

journal.window.search.response.index.read.detail = 検索の索引を読み取れませんでした。もう一度お試しください。

journal.window.search.response.invalid.day = その日は使えませんでした。

journal.window.search.response.invalid.path = そのパスは使えませんでした。

journal.window.search.response.invalid.value = その値の1つは使えませんでした。

journal.window.search.response.read.agent.absent = その日の該当種類の出力は見つかりませんでした

journal.window.search.response.read.bound = { $slot3 }読み取りでは{ $slot1 }は{ $slot2 }である必要があります

journal.window.search.response.read.entity = エンティティの結果には読み取るファイルがありません

journal.window.search.response.read.entry.fields = 索引化された項目には同じ検索結果の{ $slot1 }、{ $slot2 }、{ $slot3 }が必要です

journal.window.search.response.read.failed = ジャーナルのファイルを読み取れません

journal.window.search.response.read.file.absent = ジャーナルのファイルが見つかりません

journal.window.search.response.read.mixed.entry = 索引化された項目は{ $slot1 }、{ $slot2 }、{ $slot3 }と組み合わせられません

journal.window.search.response.read.mixed.file = { $slot1 }は{ $slot2 }、{ $slot3 }、{ $slot4 }と組み合わせられません

journal.window.search.response.read.required = { $slot1 }または{ $slot2 }が必要です

journal.window.search.response.read.suffix = パスを読む前に検索結果の{ $slot1 }サフィックスを取り除いてください

journal.window.search.response.search.failed = 現在、ジャーナルを検索できません。

journal.window.search.response.segment.invalid = 無効な区間キー

journal.window.search.response.segment.several.folders = { $segment }に複数の区間が一致しました: { $folders }。その中のファイルを読むには{ $slot1 }で指定してください。

journal.window.search.response.segment.several.streams = { $segment }に複数の区間が一致しました: { $folders }。{ $slot1 }（{ $streams }）で1つ選ぶか、その中のファイルを読むには{ $slot2 }で指定してください。

journal.window.search.response.stream.misplaced = { $slot1 }には{ $slot2 }が必要で、{ $slot3 }とは組み合わせられません

journal.window.search.status.changed = これは「{ $query }」の検索結果です。そのあとで検索条件を変更したため、もう一度検索してください。

journal.window.search.status.changed.no.words = この検索を実行したあとで条件を変更したため、もう一度検索してください。

journal.window.search.status.details = 詳細

journal.window.search.status.empty.query = ジャーナルを検索する単語またはフレーズを入力してください。

journal.window.search.status.entry.failed = { $slot1 }この項目を開けませんでした。{ $detail }

journal.window.search.status.entry.failure.details = この項目を開けませんでした。{ $detail } { $diagnostic }

journal.window.search.status.entry.failure.retry = この項目を開けませんでした。もう一度お試しください。

journal.window.search.status.entry.failure.retry.diagnostic = この項目を開けませんでした。もう一度お試しください。{ $diagnostic }

journal.window.search.status.failure.index.absent = ジャーナルを検索できませんでした: ジャーナルにはまだ検索の索引がありません。

journal.window.search.status.failure.index.empty = ジャーナルを検索できませんでした: まだ索引化されたものはありません。

journal.window.search.status.failure.index.locked = ジャーナルを検索できませんでした: 検索の索引は現在ビジー状態です。

journal.window.search.status.failure.index.unreadable = ジャーナルを検索できませんでした: 検索の索引を読み取れませんでした。

journal.window.search.status.failure.retry = ジャーナルを検索できませんでした。もう一度お試しください。

journal.window.search.status.index.rebuilding = 検索の索引を再構築しているため、古い日が一時的に見つからない場合があります。

journal.window.search.status.initial = ジャーナル全体を検索します。"完全一致フレーズ"を引用符で囲むか、上の期間で絞り込むと速く検索できます。

journal.window.search.status.loading = ジャーナルを検索しています…

journal.window.search.status.narrow = 一致結果を絞り込むには単語を追加してください。

journal.window.search.status.none = 一致する結果はありません。単語を減らすか、期間を広げてください。

journal.window.search.status.progress = { $slot1 }{ $slot2 }まだ検索しています…{ $seconds }秒経過。

journal.window.search.status.progress.all.days = { $slot1 }{ $slot2 }まだ検索しています…{ $seconds }秒経過。1日だけに絞ると、通常ははるかに速くなります。

journal.window.search.status.relaxed = 完全一致する結果が見つからなかったため、より広い一致結果を表示しています。

journal.window.search.status.retry = 再試行

journal.window.search.status.search.failed.other = { $slot1 }ジャーナルを検索できませんでした。{ $detail }

journal.window.search.transactions.only = 取引のみ

journal.window.transcripts.preview.unavailable = この記憶を開けませんでした。その日を開いて内容を確認してください。

journal.window.transcripts.accessible.label.current.time = 現在の時刻

journal.window.transcripts.accessible.label.screenshot.viewer = スクリーンショットビューアー

journal.window.transcripts.accessible.name.body.context.events = 関連するからだのデータのイベント

journal.window.transcripts.accessible.name.close = 閉じる

journal.window.transcripts.accessible.name.copy.stream.id = ストリームIDをコピー

journal.window.transcripts.accessible.name.day.timeline = この日のタイムライン

journal.window.transcripts.accessible.name.items = 項目

journal.window.transcripts.also.at.this.time = この時間帯のほかの項目:

journal.window.transcripts.also.item = { $label }、{ $span }

journal.window.transcripts.analysis.analyzing.audio = 音声 · 分析しています…

journal.window.transcripts.analysis.analyzing.image = 写真 · 分析しています…

journal.window.transcripts.analysis.analyzing.other = { $modality } · 分析しています…

journal.window.transcripts.analysis.analyzing.screen = 画面 · 分析しています…

journal.window.transcripts.analysis.failed.audio = 音声 · 分析に失敗しました

journal.window.transcripts.analysis.failed.image = 写真 · 分析に失敗しました

journal.window.transcripts.analysis.failed.other = { $modality } · 分析に失敗しました

journal.window.transcripts.analysis.failed.screen = 画面 · 分析に失敗しました

journal.window.transcripts.analysis.pending.audio = 音声 · 分析待ち

journal.window.transcripts.analysis.pending.image = 写真 · 分析待ち

journal.window.transcripts.analysis.pending.other = { $modality } · 分析待ち

journal.window.transcripts.analysis.pending.screen = 画面 · 分析待ち

journal.window.transcripts.analysis.request.failed = 分析リクエストに失敗しました

journal.window.transcripts.analysis.state.analyzing = 分析中

journal.window.transcripts.analysis.state.empty.image = 写真の詳細は見つかりませんでした

journal.window.transcripts.analysis.state.empty.no.audio = 空の録音ファイル · 音声が見つかりませんでした

journal.window.transcripts.analysis.state.empty.no.frames = 空の画面メディア · 画面の画像が見つかりませんでした

journal.window.transcripts.analysis.state.empty.no.speech = 発話が見つかりませんでした

journal.window.transcripts.analysis.state.empty.other = 何も見つかりませんでした

journal.window.transcripts.analysis.state.empty.screen = 説明できる内容はありません

journal.window.transcripts.analysis.state.failed.audio = この録音ファイルを文字起こしできませんでした

journal.window.transcripts.analysis.state.failed.final = このファイルを読み取れませんでした

journal.window.transcripts.analysis.state.failed.other = この区間を処理できませんでした

journal.window.transcripts.analysis.state.failed.screen = この画面メディアを説明できませんでした

journal.window.transcripts.analysis.state.pending = 保留中

journal.window.transcripts.analysis.state.purged = 元のファイルは利用できません

journal.window.transcripts.analysis.state.waiting.language = 文字起こし待ち

journal.window.transcripts.analyzing.label.label.analyzing = 分析しています…

journal.window.transcripts.attachment.sender = 差出人: { $sender }

journal.window.transcripts.audio.warning.capture = { $slot1 }{ $slot3 }この区間の音声は不完全な可能性があります。{ $stage }:{ $slot2 }{ $domain }（{ $code }）

journal.window.transcripts.audio.warning.history = 以前の音声コピーの試行で問題が発生しました。最新のコピーは完了しています。

journal.window.transcripts.audio.warning.incomplete = この区間の音声は不完全な可能性があります。

journal.window.transcripts.audio.warning.remix = { $slot1 }この区間の音声は不完全な可能性があります。{ $stage }:{ $slot2 }{ $state }

journal.window.transcripts.awaiting.thinking.label.label.awaiting.thinking = 思考待ち

journal.window.transcripts.body.context = 関連するからだのデータ

journal.window.transcripts.body.entries.held = { $entries_quantity ->
   *[other] 項目{ $entries }件あり
}

journal.window.transcripts.body.entry.count = { $entries_quantity ->
   *[other] 項目{ $entries }件
}

journal.window.transcripts.body.full.day = 1日分すべて

journal.window.transcripts.body.hidden.copy.hidden.you.hid.this.day.s.body = この日のからだのデータを非表示にしました。

journal.window.transcripts.body.hour = 時間

journal.window.transcripts.body.hour.with.data = { $hour } · { $summary }

journal.window.transcripts.body.hour.without.data = { $hour } · からだのデータなし

journal.window.transcripts.body.hours.remaining = { $hours_quantity ->
   *[other] ほか{ $hours }時間
}

journal.window.transcripts.body.panel.more.count = { $quantity ->
   *[other] からだのデータにほか{ $count }件
}

journal.window.transcripts.body.section.brief = まとめ

journal.window.transcripts.body.section.events = イベント

journal.window.transcripts.body.section.sources = ソース

journal.window.transcripts.body.sleep.count = { $sessions_quantity ->
   *[other] 睡眠セッション{ $sessions }回
}

journal.window.transcripts.body.workout.count = { $workouts_quantity ->
   *[other] ワークアウト{ $workouts }回
}

journal.window.transcripts.browse.absent = この日はこのソースの項目がありません

journal.window.transcripts.browse.after = 次の行

journal.window.transcripts.browse.all = すべてのソース

journal.window.transcripts.browse.at = { $time }

journal.window.transcripts.browse.back = この日に戻る

journal.window.transcripts.browse.before = 前の行

journal.window.transcripts.browse.body = からだのデータ

journal.window.transcripts.browse.choose = 時刻を選ぶ

journal.window.transcripts.browse.close = 閉じる

journal.window.transcripts.browse.compareerror = これらの日を比較できませんでした

journal.window.transcripts.browse.day = 1日全体

journal.window.transcripts.browse.dayerror = この日を読み込めませんでした。
journal.window.transcripts.browse.dayerror.remedy = もう一度お試しください。続く場合はヘルプを見てください。

journal.window.transcripts.browse.earlier = 前の時間帯

journal.window.transcripts.browse.entries = 項目

journal.window.transcripts.browse.entries.count = { $quantity ->
   *[other] 項目{ $count }件
}

journal.window.transcripts.browse.entry.absent = このリンクが指す項目はジャーナルにありません。
journal.window.transcripts.browse.entry.ambiguous = このリンクは、読み取れなかった項目を指している可能性があるため、開きませんでした。

journal.window.transcripts.browse.entry.error = この項目を読み込めませんでした。

journal.window.transcripts.browse.entry.loading = 項目を読み込んでいます…
journal.window.transcripts.browse.entry.unreadable = このリンクが指す項目を読み取れませんでした。

journal.window.transcripts.browse.filtered = ここにはこのソースの項目がありません

journal.window.transcripts.browse.four = 4時間

journal.window.transcripts.browse.future = 次は{ $time }

journal.window.transcripts.browse.gap = この時間帯に項目はありません

journal.window.transcripts.browse.gap.source = { $span }: このソースの項目はありません

journal.window.transcripts.browse.gap.span = { $span }: 項目はありません

journal.window.transcripts.browse.generated = 生成された説明

journal.window.transcripts.browse.go = 移動

journal.window.transcripts.browse.half = 30分

journal.window.transcripts.browse.hour = 1時間

journal.window.transcripts.browse.hours = 時間

journal.window.transcripts.browse.later = 次の時間帯

journal.window.transcripts.browse.line = プレビュー行{ $line }/{ $total }

journal.window.transcripts.browse.list = 一覧

journal.window.transcripts.browse.loading = プレビューを読み込んでいます

journal.window.transcripts.browse.locationerror = 位置情報を読み込めませんでした

journal.window.transcripts.browse.minute = 分を指定して移動

journal.window.transcripts.browse.missing = プレビューなし

journal.window.transcripts.browse.more = さらに表示

journal.window.transcripts.browse.nearby = この時間帯のほかの項目

journal.window.transcripts.browse.next = 次の項目

journal.window.transcripts.browse.none = 項目なし

journal.window.transcripts.browse.overview = 1日の概要

journal.window.transcripts.browse.partial = { $quantity ->
       *[other] この日の項目{ $count }件を読み取れなかったため、この日の内容は完全ではありません。ジャーナルが動いているコンピューターで、フォルダの権限またはディスクへのアクセスを確認してから、もう一度お試しください。続く場合はヘルプを見てください。
    }
journal.window.transcripts.browse.partial.heading = この日の一部を読み取れませんでした。
journal.window.transcripts.browse.partial.region = この日の内容が完全ではないという警告
journal.window.transcripts.browse.partial.resolved = この日の項目をすべて読み込みました。
journal.window.transcripts.browse.past = 前は{ $time }

journal.window.transcripts.browse.photos = 写真

journal.window.transcripts.browse.position = 項目{ $current }/{ $total }

journal.window.transcripts.browse.prev = 前の項目

journal.window.transcripts.browse.previews = プレビュー

journal.window.transcripts.browse.previewserror = プレビューを読み込めませんでした

journal.window.transcripts.browse.prompt = 項目を選ぶとここに表示されます。

journal.window.transcripts.browse.quarter = 15分

journal.window.transcripts.browse.retry = 再試行

journal.window.transcripts.browse.screen = 画面のテキスト

journal.window.transcripts.browse.sources = ソース

journal.window.transcripts.browse.start.heading = まだ何もありません。

journal.window.transcripts.browse.start.invite = デバイスにsolstoneアプリをセットアップすると、共有したものをsolstoneアプリが受け取り、すべてジャーナルに入ります。

journal.window.transcripts.browse.start.waiting = solstoneアプリはペアリング済みです。solstoneアプリが受け取ったものはジャーナルに入り、ここに表示されます。

journal.window.transcripts.browse.time = 時刻へ移動

journal.window.transcripts.browse.unknown = ソース不明

journal.window.transcripts.browse.untimed = 時刻なし

journal.window.transcripts.browse.week = 1週間の同時刻

journal.window.transcripts.browse.window = 時間帯

journal.window.transcripts.btn.label.failed.label.try.again = 再試行

journal.window.transcripts.btn.label.pending.label.analyze.now = 今すぐ分析

journal.window.transcripts.btn.title.audio.transcribe.this.segment.s.audio.and = この区間の音声を文字起こしして、テキストをジャーナルに追加します。

journal.window.transcripts.btn.title.image.describe.this.segment.s.photos.and = この区間の写真を説明して、説明をジャーナルに追加します。

journal.window.transcripts.btn.title.label.process.this.segment.and.add.the = この区間を処理して、結果をジャーナルに追加します。

journal.window.transcripts.btn.title.screen.describe.this.segment.s.screen.and = この区間の画面を説明して、説明をジャーナルに追加します。

journal.window.transcripts.button.label.close = 閉じる

journal.window.transcripts.button.label.open.details = 詳細を開く

journal.window.transcripts.consent.stretch.content.kinds = 対象は{ $content_kinds }です。

journal.window.transcripts.consent.stretch.copy.arriving.anything.still.arriving.from.a.device = デバイスからまだ届いている途中のもの

journal.window.transcripts.consent.stretch.copy.audio.audio = 音声

journal.window.transcripts.consent.stretch.copy.body.body.data = からだのデータ

journal.window.transcripts.consent.stretch.copy.import.running.anything.from.an.import.that.s = まだ実行中のインポートのもの

journal.window.transcripts.consent.stretch.copy.imported.things.you.imported = インポートした項目

journal.window.transcripts.consent.stretch.copy.in.trash.any.other.segments.from.then.that = その時間帯のほかの区間で、消去日までゴミ箱に残っているもの

journal.window.transcripts.consent.stretch.copy.inflight.to.move.those.delete.this.stretch = それらを移動するには、完了後にもう一度この時間帯を削除してください。

journal.window.transcripts.consent.stretch.copy.location.location = 位置情報

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and = 手入れしているエンティティと、それらについてジャーナルが作成した内容（言及が残っている場合があります）

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and.variant2 = 手入れしているエンティティと、それらについてジャーナルが作成した内容（消去されず、言及が残っている場合があります）

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from = そこから作られたアクティビティ、要約、エンティティ（言及が残っている場合があります）

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from.variant2 = そこから作られたアクティビティ、要約、エンティティ（消去されず、言及が残っている場合があります）

journal.window.transcripts.consent.stretch.copy.madechanges.activities.made.from.it.drop.it = この内容から作られたアクティビティからは今すぐ参照が外れ、その日と週のまとめの文章は検索から外れます。その後、ジャーナルが、選択した思考を使って、残っているものからまとめの文章を書き直します。検出されたエンティティからも参照が外れ、この内容から得られた声のサンプルは知っている声から外れます。

journal.window.transcripts.consent.stretch.copy.memories.memories.your.agents.saved.about.that = その時期についてエージェントが保存した記憶

journal.window.transcripts.consent.stretch.copy.other.other.things.in.your.journal = ジャーナル内のほかの項目

journal.window.transcripts.consent.stretch.copy.processing.anything.your.journal.is.still.working = ジャーナルがまだ処理中のもの

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now = すべて今すぐジャーナルからなくなり、復元できません。

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now.variant2 = すべて今すぐジャーナルから1つの項目としてゴミ箱へ移動し、その後消去されます。それまでは復元できます。

journal.window.transcripts.consent.stretch.copy.screen.screen = 画面

journal.window.transcripts.consent.stretch.copy.stayslead.these.stay.in.your.journal = これらはジャーナルに残ります:

journal.window.transcripts.consent.stretch.copy.title.delete.a.stretch.of.time = この時間帯を削除しますか？

journal.window.transcripts.consent.stretch.copy.title.erase.this.stretch.of.time.now = この時間帯を今すぐ消去しますか？

journal.window.transcripts.consent.stretch.copy.whole.day.whole.day.body.data.like.a = この時間帯が丸1日には及ばない日の、1日単位のからだのデータ（睡眠スコアやコンディションスコアなど）

journal.window.transcripts.consent.stretch.erase.range = ジャーナル内の{ $start_time }～{ $end_time }のすべてを消去します。

journal.window.transcripts.consent.stretch.journal.zone = 時刻はジャーナルのタイムゾーン（{ $journal_zone }）です。

journal.window.transcripts.consent.stretch.move.range = ジャーナル内の{ $start_time }～{ $end_time }のすべてを移動します。

journal.window.transcripts.consent.trash.copy.analysis.analysis.stored.with.it = 一緒に保存された分析

journal.window.transcripts.consent.trash.copy.audio.audio = 音声

journal.window.transcripts.consent.trash.copy.conversation.conversation = 会話

journal.window.transcripts.consent.trash.copy.erase.if.it.s.the.last.segment = これがそのインポートの最後の区間である場合、インポート自体、残していたファイル、ゴミ箱にあるそのインポートの区間も、すべて一緒に消去されます。

journal.window.transcripts.consent.trash.copy.erase.if.these.include.the.last.segments = これらにあるインポートの最後の区間が含まれる場合、そのインポート自体、残していたファイル、ゴミ箱にあるそのインポートの区間も、すべて一緒に消去されます。

journal.window.transcripts.consent.trash.copy.erasefound.detected.entities.drop.them.too.and = 検出されたエンティティからも参照が外れ、そこからの声のサンプルは知っている声から外れます。手入れ中のエンティティは消去されず、ジャーナルがエンティティについて書いた内容に言及が残る場合があります。

journal.window.transcripts.consent.trash.copy.eraselead.this.erases.each.segment.s.own = 各区間の次のものを消去します:

journal.window.transcripts.consent.trash.copy.erasenow.erase.now = 今すぐ消去

journal.window.transcripts.consent.trash.copy.erasereach.they.leave.your.journal.now.and = 今すぐジャーナルからなくなり、復元できません。

journal.window.transcripts.consent.trash.copy.erasestays.activities.made.from.them.drop.them = これらの区間から作られたアクティビティからは今すぐ参照が外れ、それぞれの日と週のまとめの文章は検索から外れます。その後、ジャーナルが、選択した思考を使って、残っているものからまとめの文章を書き直します。

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and = 検出されたエンティティからも参照が外れ、そこからの声のサンプルは知っている声から外れます。手入れ中のエンティティは残り、ジャーナルがエンティティについて書いた内容に言及が残る場合があります。

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and.variant2 = 検出されたエンティティからも参照が外れ、そこからの声のサンプルは知っている声から外れます。手入れ中のエンティティは消去されず、ジャーナルがエンティティについて書いた内容に言及が残る場合があります。

journal.window.transcripts.consent.trash.copy.imported.content = インポートした内容

journal.window.transcripts.consent.trash.copy.lead.this.erases.the.segment.s.own = この区間の次のものを消去します:

journal.window.transcripts.consent.trash.copy.lead.this.moves.the.segment.s.own = この区間の次のものを移動します:

journal.window.transcripts.consent.trash.copy.location.location = 位置情報

journal.window.transcripts.consent.trash.copy.many.the.files.its.import.kept.stay = ほかの区間が引き続き元ファイルを使っているため、このインポートが残していたファイルはジャーナルに残ります。ファイルを削除するには、インポートを削除してください。

journal.window.transcripts.consent.trash.copy.manyone.other.segment.from.those.imports.in = ゴミ箱にある、それらのインポートのほかの区間1個も消去されます。

journal.window.transcripts.consent.trash.copy.messages.message = メッセージ

journal.window.transcripts.consent.trash.copy.messages.messages = メッセージ

journal.window.transcripts.consent.trash.copy.move.if.it.s.the.last.segment = これがそのインポートの最後の区間である場合、インポートと残していたファイルも一緒にゴミ箱へ移動します。

journal.window.transcripts.consent.trash.copy.move.if.these.include.the.last.segments = これらにあるインポートの最後の区間が含まれる場合、そのインポートと残していたファイルも一緒にゴミ箱へ移動します。

journal.window.transcripts.consent.trash.copy.movefound.detected.entities.drop.them.too.and = 検出されたエンティティからも参照が外れ、そこからの声のサンプルは知っている声から外れます。手入れ中のエンティティは残り、ジャーナルがエンティティについて書いた内容に言及が残る場合があります。

journal.window.transcripts.consent.trash.copy.movelead.this.moves.each.segment.s.own = 各区間の次のものを移動します:

journal.window.transcripts.consent.trash.copy.movereach.they.leave.your.journal.now.and = 今すぐジャーナルからゴミ箱へ移動し、その後消去されます。それまではそれぞれ復元できます。

journal.window.transcripts.consent.trash.copy.movestays.activities.made.from.them.drop.them = これらの区間から作られたアクティビティからは今すぐ参照が外れ、それぞれの日と週のまとめの文章は検索から外れます。その後、ジャーナルが、選択した思考を使って、残っているものからまとめの文章を書き直します。

journal.window.transcripts.consent.trash.copy.movetotrash.move.to.trash = ゴミ箱へ移動

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from = これがそのインポートの最後の区間であるため、インポート履歴の行も一緒に消去されます。

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from.variant2 = これがそのインポートの最後の区間であるため、インポート履歴の行も一緒にゴミ箱へ移動します。

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from = これがそのインポートの最後の区間であるため、残していたファイルとインポート履歴の行も一緒に消去されます。

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from.variant2 = これがそのインポートの最後の区間であるため、残していたファイルとインポート履歴の行も一緒にゴミ箱へ移動します。

journal.window.transcripts.consent.trash.copy.one.the.file.import.kept.stays.in = ほかの区間が引き続き元ファイルを使っているため、1件のインポートが残していたファイルはジャーナルに残ります。ファイルを削除するには、インポート画面でそのインポートを削除してください。

journal.window.transcripts.consent.trash.copy.one.the.file.it.came.from.stays = ほかの区間が引き続き元ファイルを使っているため、元のファイルはジャーナルに残ります。ファイルを削除するには、インポートを削除してください。

journal.window.transcripts.consent.trash.copy.one.the.import.s.other.segment.in = ゴミ箱にあるそのインポートのほかの区間も一緒に消去されます。

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the = これには1件のインポートの最後の区間が含まれるため、残していたファイルとインポート履歴の行も消去されます。

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the.variant2 = これには1件のインポートの最後の区間が含まれるため、残していたファイルとインポート履歴の行もゴミ箱へ移動します。

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the = これには1件のインポートの最後の区間が含まれるため、インポート履歴の行も消去されます。

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the.variant2 = これには1件のインポートの最後の区間が含まれるため、インポート履歴の行もゴミ箱へ移動します。

journal.window.transcripts.consent.trash.copy.oneone.other.segment.from.that.import.in = ゴミ箱にあるそのインポートのほかの区間1個も消去されます。

journal.window.transcripts.consent.trash.copy.openimport.open.the.import = インポートを開く

journal.window.transcripts.consent.trash.copy.photo.photo = 写真

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and = 今すぐジャーナルからなくなり、復元できません。

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and.variant2 = 今すぐジャーナルからゴミ箱へ移動し、その後消去されます。それまでは復元できます。

journal.window.transcripts.consent.trash.copy.screen.screen.frames = 画面の画像

journal.window.transcripts.consent.trash.copy.screenshot.screenshot = スクリーンショット

journal.window.transcripts.consent.trash.copy.stays.activities.made.from.it.drop.it = この区間から作られたアクティビティからは今すぐ参照が外れ、その日と週のまとめの文章は検索から外れます。その後、ジャーナルが、選択した思考を使って、残っているものからまとめの文章を書き直します。

journal.window.transcripts.consent.trash.copy.title.delete.segment = 区間を削除しますか？

journal.window.transcripts.consent.trash.copy.title.erase.this.segment.now = この区間を今すぐ消去しますか？

journal.window.transcripts.consent.trash.copy.transcript.transcript = 文字起こし

journal.window.transcripts.consent.trash.copy.unknown.any.file.its.import.kept.stays = ほかの区間が引き続き元ファイルを使っているため、このインポートが残していたファイルはジャーナルに残ります。ファイルを削除するには、インポートを削除してください。

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from = これがそのインポートの最後の区間であるため、残していたファイルとインポート履歴の行も一緒に消去されます。

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from.variant2 = これがそのインポートの最後の区間であるため、残していたファイルとインポート履歴の行も一緒にゴミ箱へ移動します。

journal.window.transcripts.consent.trash.import.erase.files.count = { $retained_files_quantity ->
   *[other] これがそのインポートの最後の区間であるため、残していたファイル{ $retained_files }個とインポート履歴の行も一緒に消去されます。
}

journal.window.transcripts.consent.trash.import.erase.named = これが{ $import_name }の最後の区間であるため、そのファイルとインポート履歴の行も一緒に消去されます。

journal.window.transcripts.consent.trash.import.move.files.count = { $retained_files_quantity ->
   *[other] これがそのインポートの最後の区間であるため、残していたファイル{ $retained_files }個とインポート履歴の行も一緒にゴミ箱へ移動します。
}

journal.window.transcripts.consent.trash.import.move.named = これが{ $import_name }の最後の区間であるため、そのファイルとインポート履歴の行も一緒にゴミ箱へ移動します。

journal.window.transcripts.consent.trash.import.pending.count = { $waiting_segments_quantity ->
   *[other] ゴミ箱にあるそのインポートのほかの区間{ $waiting_segments }個も一緒に消去されます。
}

journal.window.transcripts.consent.trash.import.set.erase.named = これには{ $import_name }の最後の区間が含まれるため、そのファイルとインポート履歴の行も消去されます。

journal.window.transcripts.consent.trash.import.set.move.named = これには{ $import_name }の最後の区間が含まれるため、そのファイルとインポート履歴の行もゴミ箱へ移動します。

journal.window.transcripts.consent.trash.import.set.pending.count = { $waiting_segments_quantity ->
   *[other] ゴミ箱にあるそのインポートのほかの区間{ $waiting_segments }個も消去されます。
}

journal.window.transcripts.consent.trash.import.stay.named = ほかの区間が引き続き元ファイルを使っているため、元のファイル{ $import_name }はジャーナルに残ります。ファイルを削除するには、インポートを削除してください。

journal.window.transcripts.consent.trash.imports.set.erase.count = { $imports_quantity ->
   *[other] これには{ $imports }件のインポートの最後の区間が含まれるため、残していたファイルとインポート履歴の行も消去されます。
}

journal.window.transcripts.consent.trash.imports.set.erase.without.files.count = { $imports_quantity ->
   *[other] これには{ $imports }件のインポートの最後の区間が含まれるため、インポート履歴の行も消去されます。
}

journal.window.transcripts.consent.trash.imports.set.move.count = { $imports_quantity ->
   *[other] これには{ $imports }件のインポートの最後の区間が含まれるため、残していたファイルとインポート履歴の行もゴミ箱へ移動します。
}

journal.window.transcripts.consent.trash.imports.set.move.without.files.count = { $imports_quantity ->
   *[other] これには{ $imports }件のインポートの最後の区間が含まれるため、インポート履歴の行もゴミ箱へ移動します。
}

journal.window.transcripts.consent.trash.imports.set.pending.count = { $waiting_segments_quantity ->
   *[other] ゴミ箱にあるそれらのインポートのほかの区間{ $waiting_segments }個も消去されます。
}

journal.window.transcripts.consent.trash.imports.stay.count = { $imports_quantity ->
   *[other] ほかの区間が引き続き元ファイルを使っているため、{ $imports }件のインポートが残していたファイルはジャーナルに残ります。ファイルを削除するには、インポート画面で該当するインポートを削除してください。
}

journal.window.transcripts.consent.trash.imports.stay.named = ほかの区間が引き続き元ファイルを使っているため、{ $import_name }はジャーナルに残ります。ファイルを削除するには、インポート画面で該当するインポートを削除してください。

journal.window.transcripts.consent.trash.media.size = 現在の元メディアのサイズ: { $media_size }

journal.window.transcripts.consent.trash.photo.library.stays = 写真ライブラリ側は何も変更されません。削除した写真は、今後の同期でも戻りません。

journal.window.transcripts.consent.trash.selection.erase.title = { $segments_quantity ->
   *[other] 区間{ $segments }個を今すぐ消去しますか？
}

journal.window.transcripts.consent.trash.selection.more = { $segments_quantity ->
   *[other] ほか{ $segments }個
}

journal.window.transcripts.consent.trash.selection.move.title = { $segments_quantity ->
   *[other] 区間{ $segments }個を削除しますか？
}

journal.window.transcripts.conversation.reason.insufficient.evidence = 元のファイルには、音声か文字かの手がかりがありません。

journal.window.transcripts.conversation.reason.origin.unknown = どのファイルから来たのかジャーナルにはわかりません。

journal.window.transcripts.conversation.reason.original.missing = 元のファイルがジャーナルにありません。

journal.window.transcripts.conversation.unresolved = この会話が話したものか書いたものか、ジャーナルにはわかりません。

journal.window.transcripts.conversation.why = 理由

journal.window.transcripts.damaged.body.kept = { $valid_quantity ->
   *[other] { $damaged_quantity ->
       *[other] 正常な行を{ $valid }行残しました。破損した行は読み込まれませんでした。
    }
}

journal.window.transcripts.damaged.body.kept.tail = { $valid_quantity ->
   *[other] { $damaged_quantity ->
       *[other] 正常な行を{ $valid }行残しました。末尾の破損した行は読み込まれませんでした。
    }
}

journal.window.transcripts.damaged.body.none = { $damaged_quantity ->
   *[other] 破損した行は読み込まれませんでした。
}

journal.window.transcripts.damaged.body.none.tail = { $damaged_quantity ->
   *[other] 末尾の破損した行は読み込まれませんでした。
}

journal.window.transcripts.damaged.details.row = { $damaged_quantity ->
   *[other] { $valid_quantity ->
       *[other] { $file } · 破損{ $damaged }件 · 正常{ $valid }件を残しました
    }
}

journal.window.transcripts.damaged.details.row.tail = { $damaged_quantity ->
   *[other] { $valid_quantity ->
       *[other] { $file } · 末尾に破損{ $damaged }件 · 正常{ $valid }件を残しました
    }
}

journal.window.transcripts.damaged.details.trigger = 技術的な詳細

journal.window.transcripts.damaged.headline = { $damaged_quantity ->
   *[other] 破損した行が{ $damaged }行あり、読み取れませんでした
}

journal.window.transcripts.damaged.set.aside.action = { $damaged_quantity ->
   *[other] 破損した行を別に取り分ける
}

journal.window.transcripts.damaged.set.aside.busy = 別に取り分けています…

journal.window.transcripts.damaged.set.aside.confirm.action = 別に取り分ける

journal.window.transcripts.damaged.set.aside.confirm.body = { $damaged_quantity ->
   *[other] ジャーナルは破損した行を同じフォルダ内の付属ファイルへ移動し、正常な行をすべて残します。何も削除されません。
}

journal.window.transcripts.damaged.set.aside.confirm.title = { $damaged_quantity ->
   *[other] 破損した行{ $damaged }行を別に取り分けますか？
}

journal.window.transcripts.damaged.set.aside.failed = 別に取り分けられませんでした。もう一度お試しください。

journal.window.transcripts.date.last.weekday = { $slot1 }先週の{ $weekday }

journal.window.transcripts.date.narrow.friday = 金

journal.window.transcripts.date.narrow.monday = 月

journal.window.transcripts.date.narrow.saturday = 土

journal.window.transcripts.date.narrow.sunday = 日

journal.window.transcripts.date.narrow.thursday = 木

journal.window.transcripts.date.narrow.tuesday = 火

journal.window.transcripts.date.narrow.wednesday = 水

journal.window.transcripts.date.next.week = 次の週

journal.window.transcripts.date.previous.week = 前の週

journal.window.transcripts.date.today = 今日

journal.window.transcripts.date.today.narrow = 今日

journal.window.transcripts.date.years = 年

journal.window.transcripts.date.yesterday = 昨日

journal.window.transcripts.day.latest = 最新: { $device }（{ $time }）

journal.window.transcripts.day.load.error.status = この日のデータを読み込めませんでした:{ $slot1 }{ $status }

journal.window.transcripts.day.load.retry = 再試行

journal.window.transcripts.desktop.active = コンピューターを使用中

journal.window.transcripts.desktop.idle = コンピューターは操作なし

journal.window.transcripts.desktop.locked = コンピューターはロック中

journal.window.transcripts.desktop.terminal = ターミナル

journal.window.transcripts.desktop.unavailable = デスクトップのアクティビティの一部を読み取れませんでした

journal.window.transcripts.disclosure.label.recent.raw.signal.rows = 最近の生シグナル行

journal.window.transcripts.entries.quantity = { $items_quantity ->
   *[other] 文字起こしの項目（{ $items }件）
}

journal.window.transcripts.entries.show.remaining = { $remaining_quantity ->
   *[other] このブロックの残りを表示（ほか{ $remaining }件）→
}

journal.window.transcripts.entries.shown = { $shown_quantity ->
   *[other] { $total_quantity ->
       *[other] 文字起こしの項目（{ $total }件中{ $shown }件を表示）
    }
}

journal.window.transcripts.entry.play.from.time = { $time }から再生

journal.window.transcripts.entry.possible.name = （名前の候補: { $entity_name }）

journal.window.transcripts.field.label.segments.in.this.range = この範囲の区間

journal.window.transcripts.folder.activity.heading = フォルダのアクティビティ

journal.window.transcripts.folder.delete.part = フォルダのアクティビティ

journal.window.transcripts.folder.delete.reassurance = フォルダ側は何も変更されません。

journal.window.transcripts.folder.details.only = 詳細のみ

journal.window.transcripts.folder.origin = { $domain }から

journal.window.transcripts.folder.rail.label = フォルダ

journal.window.transcripts.folder.revision = リビジョン

journal.window.transcripts.folder.summary.all.content = ファイル{ $count }個 · すべて内容あり

journal.window.transcripts.folder.summary.all.details = ファイル{ $count }個 · 詳細のみ

journal.window.transcripts.folder.summary.mixed = ファイル{ $count }個 · 内容あり{ $content }個 · 詳細のみ{ $details }個

journal.window.transcripts.folder.summary.one.content = ファイル1個 · 内容あり

journal.window.transcripts.folder.summary.one.details = ファイル1個 · 詳細のみ

journal.window.transcripts.folder.verb.added = 追加

journal.window.transcripts.folder.verb.edited = 編集

journal.window.transcripts.folder.verb.removed = 削除

journal.window.transcripts.folder.verb.renamed = 名前変更

journal.window.transcripts.folder.verb.revised = 改訂

journal.window.transcripts.glow.audio.clip.at = 音声クリップ · { $time }

journal.window.transcripts.glow.audio.expired = 元の音声は利用できません

journal.window.transcripts.glow.delete.erase.learning.note.both = このglowを消去すると、このglowがジャーナルに教えた声と顔についての内容も削除されます。

journal.window.transcripts.glow.delete.erase.learning.note.face = このglowを消去すると、このglowがジャーナルに教えた顔についての内容も削除されます。

journal.window.transcripts.glow.delete.erase.learning.note.voice = このglowを消去すると、このglowがジャーナルに教えた声についての内容も削除されます。

journal.window.transcripts.glow.delete.erase.title = このglowを今すぐ消去

journal.window.transcripts.glow.delete.learning.note.both = このglowをゴミ箱へ移動すると、このglowがジャーナルに教えた声と顔についての内容も外れます。復元するとすべて元に戻ります。

journal.window.transcripts.glow.delete.learning.note.face = このglowをゴミ箱へ移動すると、このglowがジャーナルに教えた顔についての内容も外れます。復元するとすべて元に戻ります。

journal.window.transcripts.glow.delete.learning.note.voice = このglowをゴミ箱へ移動すると、このglowがジャーナルに教えた声についての内容も外れます。復元するとすべて元に戻ります。

journal.window.transcripts.glow.delete.part.frames = カメラ画像

journal.window.transcripts.glow.delete.part.tapped = タップしたメモ

journal.window.transcripts.glow.delete.part.typed = 入力した言葉

journal.window.transcripts.glow.delete.title = glowを削除

journal.window.transcripts.glow.frame.empty = この画像について説明された内容はありません

journal.window.transcripts.glow.frame.failed = このカメラ画像を説明できませんでした

journal.window.transcripts.glow.frame.front = 前面カメラ

journal.window.transcripts.glow.frame.group = { $frames_quantity ->
   *[other] { $lens } · 画像{ $frames }枚
}

journal.window.transcripts.glow.frame.group.both = { $frames_quantity ->
   *[other] 前面カメラと背面カメラ · 画像{ $frames }枚
}

journal.window.transcripts.glow.frame.pending = このカメラ画像はまだ説明されていません

journal.window.transcripts.glow.frame.rear = 背面カメラ

journal.window.transcripts.glow.frame.viewer.label = カメラ画像ビューアー

journal.window.transcripts.glow.frames.expired = { $frames_quantity ->
   *[other] 元のカメラ画像は利用できません
}

journal.window.transcripts.glow.heading = glow · { $device }

journal.window.transcripts.glow.label = glow

journal.window.transcripts.glow.speaker.you = 自分

journal.window.transcripts.glow.tab.frames = カメラ画像

journal.window.transcripts.glow.tapped.label = タップ

journal.window.transcripts.glow.typed.label = 入力

journal.window.transcripts.glow.voice.empty = このクリップに発話は見つかりませんでした

journal.window.transcripts.glow.voice.failed = このクリップを文字起こしできませんでした

journal.window.transcripts.glow.voice.pending = 音声クリップはまだ文字起こしされていません

journal.window.transcripts.granola.copy.attendees.attendees = 出席者

journal.window.transcripts.granola.copy.calendar.calendar.event = カレンダーの予定

journal.window.transcripts.granola.copy.heading.granola.s.notes.on.this.meeting = { $slot1 }のこの会議のメモ

journal.window.transcripts.granola.copy.notranscript.granola.has.no.transcript.for.this = { $slot1 }にこの会議の文字起こしはありません。

journal.window.transcripts.granola.copy.open.open.in.granola = { $slot1 }で開く

journal.window.transcripts.granola.copy.privatenotes.your.notes = 自分のメモ

journal.window.transcripts.granola.copy.speakerassistive.as.granola.labelled.the.speaker = { $slot1 }が付けた話者ラベル

journal.window.transcripts.granola.copy.summary.summary = 要約

journal.window.transcripts.kind.audio.and.screen = 音声と画面

journal.window.transcripts.kind.audio.plus.screen = 音声 + 画面

journal.window.transcripts.kind.desktop.activity = デスクトップのアクティビティ

journal.window.transcripts.kind.location = 位置情報

journal.window.transcripts.kind.pages = ページ

journal.window.transcripts.kind.photos = 写真

journal.window.transcripts.legend.failed = 処理できませんでした

journal.window.transcripts.link.label.open.full.body.day = その日のからだのデータ全体を開く

journal.window.transcripts.link.label.open.in.map = 地図で開く

journal.window.transcripts.location.only.readings = { $readings_quantity ->
   *[other] この区間には位置情報のみが入っています: 位置の読み取り{ $readings }件。
}

journal.window.transcripts.location.show.count = { $segments_quantity ->
   *[other] 位置情報の区間{ $segments }個を表示
}

journal.window.transcripts.media.audio.duration = 区間の音声 ·{ $slot1 }{ $duration }

journal.window.transcripts.media.audio.format.unsupported = 非対応の形式です

journal.window.transcripts.media.audio.label = 区間の音声

journal.window.transcripts.media.frame.count = { $frames_quantity ->
   *[other] 画像{ $frames }枚
}

journal.window.transcripts.media.frames.decoding = { $decoded_quantity ->
   *[other] { $total_quantity ->
       *[other] キーフレームをデコードしています: { $decoded }/{ $total }（{ $percent }%）…
    }
}

journal.window.transcripts.media.original.audio = この区間の元の音声

journal.window.transcripts.media.original.audio.waiting = この区間の元の音声はゴミ箱にあります

journal.window.transcripts.media.original.screen = この区間の元の画面メディア

journal.window.transcripts.media.original.screen.waiting = この区間の元の画面メディアはゴミ箱にあります

journal.window.transcripts.media.pending.duration = 長さ:{ $slot1 }{ $value }

journal.window.transcripts.media.pending.raw.media = 元のメディア:{ $slot1 }{ $value }

journal.window.transcripts.media.removal.import = インポート時に録音ファイルは残しませんでした

journal.window.transcripts.media.removal.missing.unrecorded.audio = この区間の元の音声は見つからず、削除の記録もありません。

journal.window.transcripts.media.removal.missing.unrecorded.screen = この区間の元の画面メディアは見つからず、削除の記録もありません。

journal.window.transcripts.media.removal.offload = { $slot1 }{ $slot2 }バックアップにコピーされたあと、自分で{ $what }を削除しました

journal.window.transcripts.media.removal.owner = { $slot1 }自分で{ $what }を削除しました

journal.window.transcripts.media.removal.owner.voice = { $slot1 }{ $slot2 }言葉を保存したあと、ジャーナルが{ $what }を削除しました

journal.window.transcripts.media.removal.policy = { $slot1 }{ $slot2 }保持設定の対象になったあと、自分で{ $what }を削除しました

journal.window.transcripts.media.removal.unavailable = { $slot1 }{ $what }はもうジャーナルにありません

journal.window.transcripts.media.screen.activity = 画面のアクティビティ

journal.window.transcripts.media.screen.image = 画面の画像

journal.window.transcripts.media.size.audio = 音声:{ $slot1 }{ $size }

journal.window.transcripts.media.size.photo = 写真:{ $slot1 }{ $size }

journal.window.transcripts.media.size.screen = 画面:{ $slot1 }{ $size }

journal.window.transcripts.media.trash.copy.desc.you.can.recover.it.there.until = 消去されるまで、そこで復元できます。

journal.window.transcripts.media.trash.copy.link.open.trash = ゴミ箱を開く

journal.window.transcripts.media.video.error.code = コード:{ $slot1 }{ $code }

journal.window.transcripts.message.assistant = アシスタント

journal.window.transcripts.message.attached = 添付: { $name }

journal.window.transcripts.message.cc.only = CC: { $cc }

journal.window.transcripts.message.forwarded.from = { $author }から転送

journal.window.transcripts.message.forwarded.heading = 転送メッセージ

journal.window.transcripts.message.open.document = 書類を開く

journal.window.transcripts.message.possible.quote = 引用の可能性あり

journal.window.transcripts.message.reply.to = { $author }への返信 · { $date }

journal.window.transcripts.message.reply.to.undated = { $author }への返信

journal.window.transcripts.message.show.from.start = 最初から表示

journal.window.transcripts.message.to = 宛先: { $recipients }

journal.window.transcripts.message.to.cc = 宛先: { $recipients } · CC: { $cc }

journal.window.transcripts.message.to.everyone = 全員宛て

journal.window.transcripts.message.to.only = 宛先: { $recipient }のみ

journal.window.transcripts.message.truncated = このメッセージの続きは残されませんでした。

journal.window.transcripts.message.truncated.chars = { $chars_quantity ->
   *[other] このメッセージの続きは残されませんでした（{ $chars }文字カット）。
}

journal.window.transcripts.message.unknown = 不明

journal.window.transcripts.message.words.before = { $words_quantity ->
   *[other] この一節の前の{ $words }語
}

journal.window.transcripts.message.you = 自分

journal.window.transcripts.moment.nav.label = この時間帯の項目

journal.window.transcripts.moment.nav.position = { $current }/{ $total }

journal.window.transcripts.moment.stack.accessible = { $summary }、{ $details }

journal.window.transcripts.moment.stack.items = { $count_quantity ->
   *[other] 項目{ $count }件
}

journal.window.transcripts.moment.stack.photos = { $count_quantity ->
   *[other] 写真{ $count }枚
}

journal.window.transcripts.moment.stack.screenshots = { $count_quantity ->
   *[other] スクリーンショット{ $count }枚
}

journal.window.transcripts.notice.age.days = { $count }日

journal.window.transcripts.notice.age.hours = { $count }時間

journal.window.transcripts.notice.age.minutes = { $count }分

journal.window.transcripts.option.label.choose.a.segment = 区間を選択

journal.window.transcripts.owner.desc.no.observations.were.found.for.this = この日の観測値は見つかりませんでした

journal.window.transcripts.owner.desc.now.pick.a.block.in.the = 詳細列でブロックを選ぶと読めます

journal.window.transcripts.owner.desc.pick.part.of.the.day.on = 左側でこの日の時間帯を選び、次に詳細列でブロックを選ぶと読めます

journal.window.transcripts.owner.desc.reload.to.try.again = 再読み込みして、もう一度お試しください。

journal.window.transcripts.owner.desc.something.went.wrong.decoding.the.screen = 画面データのデコード中に問題が発生しました。区間を選び直してみてください。

journal.window.transcripts.owner.desc.something.went.wrong.loading.the.transcript = 文字起こしの読み込み中に問題が発生しました。区間を選び直すか、ページを更新してください。

journal.window.transcripts.owner.desc.this.segment.has.no.audio.content = この区間には音声の内容がありません

journal.window.transcripts.owner.desc.this.segment.has.no.imported.mentra = この区間にはインポートされた{ $slot1 }のテレメトリがありません

journal.window.transcripts.owner.desc.this.segment.has.no.page.content = この区間にはページの内容がありません

journal.window.transcripts.owner.desc.this.segment.has.no.photos = この区間には写真がありません

journal.window.transcripts.owner.desc.this.segment.has.no.screen.observations = この区間には画面の観測値がありません

journal.window.transcripts.owner.desc.this.segment.has.no.transcript.content = この区間には文字起こしの内容がありません

journal.window.transcripts.owner.desc.try.again.in.a.moment = しばらくしてから、もう一度お試しください

journal.window.transcripts.owner.heading.couldn.t.load.body.context = 関連するからだのデータを読み込めませんでした

journal.window.transcripts.owner.heading.couldn.t.load.screen.entries = 画面の項目を読み込めませんでした

journal.window.transcripts.owner.heading.couldn.t.load.this.segment = この区間を読み込めませんでした

journal.window.transcripts.owner.heading.no.audio.entries = 音声の項目はありません

journal.window.transcripts.owner.heading.no.page.entries = ページの項目はありません

journal.window.transcripts.owner.heading.no.photos = 写真はありません

journal.window.transcripts.owner.heading.no.screen.entries = 画面の項目はありません

journal.window.transcripts.owner.heading.no.signal.context = シグナルのコンテキストはありません

journal.window.transcripts.owner.heading.no.transcript.entries = 文字起こしの項目はありません

journal.window.transcripts.owner.heading.nothing.here = ここには何もありません

journal.window.transcripts.owner.heading.transcripts.couldn.t.be.loaded = 文字起こしを読み込めませんでした。

journal.window.transcripts.owner.heading.your.day.at.a.glance = この日の概要

journal.window.transcripts.owner.status.or.action.couldn.t.copy.stream.id = ストリームIDをコピーできませんでした

journal.window.transcripts.owner.status.or.action.stream.id.copied = ストリームIDをコピーしました

journal.window.transcripts.photo.copy.captionlabel.your.note = 自分のメモ

journal.window.transcripts.photo.copy.descriptionlabel.generated.description = 生成された説明

journal.window.transcripts.photo.copy.label.photo = 写真

journal.window.transcripts.photo.copy.noprocessing.thinking.isn.t.set.up.yet = 思考がまだセットアップされていないため、この写真はまだ説明されていません。

journal.window.transcripts.photo.copy.noprocessingaction.set.up.thinking = 思考をセットアップ

journal.window.transcripts.photo.copy.pending = この写真はまだ説明されていません。今日の写真が先に、それより前の写真はあとに処理されます。

journal.window.transcripts.photo.copy.unavailable.this.photo.couldn.t.be.described = この写真を説明できませんでした。写真はジャーナルに残ります。

journal.window.transcripts.photo.copy.uploadfallback.no.date.in.photo.placed.at = 写真に日付がありません · インポート日時に配置

journal.window.transcripts.photo.copy.viewerlabel.photo.viewer = 写真ビューアー

journal.window.transcripts.raw.json.summary = 生の{ $json_label }、{ $summary }

journal.window.transcripts.response.detail.day.not.found = 日付が見つかりません

journal.window.transcripts.response.detail.day.stream.and.segment.name.one = day、stream、segmentで1つの区間を指定します

journal.window.transcripts.response.detail.failed.to.create.analysis.marker.detail = 分析マーカーの作成に失敗しました:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.failed.to.start.analysis.detail = 分析の開始に失敗しました:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.file.not.found = ファイルが見つかりません

journal.window.transcripts.response.detail.invalid.day.format = 日付の形式が無効です

journal.window.transcripts.response.detail.invalid.delete.body = 無効な削除リクエスト本文

journal.window.transcripts.response.detail.invalid.month.format = 無効な月形式

journal.window.transcripts.response.detail.invalid.segment.in.the.set = セット内に無効な区間があります

journal.window.transcripts.response.detail.invalid.segment.key.format = 無効な区間キー形式

journal.window.transcripts.response.detail.invalid.segment.path = 無効な区間パス

journal.window.transcripts.response.detail.invalid.stream.format = 無効なストリーム形式

journal.window.transcripts.response.detail.invalid.stretch.body = 無効な時間帯リクエスト本文

journal.window.transcripts.response.detail.modality.must.be.audio.screen.or = modalityは{ $slot1 }である必要があります

journal.window.transcripts.response.detail.raw.media.is.no.longer.available = 元のメディアはもう利用できません

journal.window.transcripts.response.detail.saying.who.said.a.line.needs = 発言者の指定には所有者の操作が必要です

journal.window.transcripts.response.detail.segment.directory.not.found = 区間ディレクトリが見つかりません

journal.window.transcripts.response.detail.segment.modality.is.already.analyzed = この区間のモダリティはすでに分析済みです

journal.window.transcripts.response.detail.segment.not.found = 区間が見つかりません

journal.window.transcripts.response.detail.source.and.sentence.id.name.the = sourceと{ $slot1 }で行を指定します

journal.window.transcripts.response.detail.speaker.is.kind.owner.kind.person = speakerは{ $slot1 }、{ $slot2 }、または{ $slot3 }です

journal.window.transcripts.response.detail.the.delete.task.stopped = 削除タスクが停止しました

journal.window.transcripts.response.detail.the.preview.task.stopped = プレビュータスクが停止しました

journal.window.transcripts.response.detail.the.stretch.holds.no.segment = この時間帯には区間がありません

journal.window.transcripts.response.detail.the.stretch.task.stopped = 時間帯のタスクが停止しました

journal.window.transcripts.response.detail.unregistered.media.extension = 未登録のメディア拡張子

journal.window.transcripts.response.detail.workout.not.found = ワークアウトが見つかりません

journal.window.transcripts.response.error.analysis.couldn.t.run.because.the = 元のメディアがもう利用できないため、分析を実行できませんでした。

journal.window.transcripts.response.error.choose.days.or.less = 31日以内の期間を選んでください。

journal.window.transcripts.response.error.nothing.from.that.time.could.go = その時間帯のもので、ゴミ箱へ移動できるものはありませんでした。

journal.window.transcripts.response.error.one.of.those.values.couldn.t = その値の1つは使えませんでした。

journal.window.transcripts.response.error.only.you.can.say.who.said = 誰の発言かを指定できるのは自分だけです。

journal.window.transcripts.response.error.reason.nothing.was.deleted = { $reason }。何も削除されていません。

journal.window.transcripts.response.error.that.action.isn.t.available.in = その操作は、現在の状態では利用できません。

journal.window.transcripts.response.error.that.day.couldn.t.be.used = その日は使えませんでした。

journal.window.transcripts.response.error.that.delete.couldn.t.be.read = その削除要求を読み取れなかったため、何も削除されませんでした。

journal.window.transcripts.response.error.that.file.couldn.t.be.read = そのファイルは読み取れませんでした。

journal.window.transcripts.response.error.that.file.isn.t.available = そのファイルは利用できません。

journal.window.transcripts.response.error.that.month.couldn.t.be.used = その月は使えませんでした。

journal.window.transcripts.response.error.that.path.couldn.t.be.used = そのパスは使えませんでした。

journal.window.transcripts.response.error.that.request.didn.t.finish = そのリクエストは完了しませんでした。

journal.window.transcripts.response.error.that.segment.or.stream.couldn.t = その区間またはストリームは使えませんでした。

journal.window.transcripts.response.error.that.stretch.couldn.t.be.read = その時間帯を読み取れなかったため、何も削除されていません。

journal.window.transcripts.response.error.that.workout.isn.t.in.your = そのワークアウトはジャーナルにありません。

journal.window.transcripts.response.error.the.end.has.to.be.after = 終了は開始より後である必要があります。

journal.window.transcripts.response.error.who.said.that.line.couldn.t = 誰の発言かを保存できませんでした。

journal.window.transcripts.response.error.your.journal.couldn.t.finish.that = 削除を完了できませんでした。再読み込みして確認してください。

journal.window.transcripts.response.error.your.journal.couldn.t.move.that = ゴミ箱へ移動できなかったため、何も削除されませんでした。

journal.window.transcripts.response.error.your.journal.couldn.t.move.that.variant2 = ゴミ箱へ移動できませんでした。

journal.window.transcripts.response.error.your.journal.couldn.t.read.what = ジャーナルはその削除で何が対象になるか読み取れませんでした。

journal.window.transcripts.response.set.member.failed = ゴミ箱へ移動できませんでした。

journal.window.transcripts.response.set.member.held = { $reason }。

journal.window.transcripts.response.set.member.missing = その区間はジャーナルにありません。

journal.window.transcripts.screenshot.copy.j1.screenshot = スクリーンショット

journal.window.transcripts.screenshot.copy.j3.the.text.in.this.screenshot.isn = このスクリーンショットのテキストはまだ検索できません。今日のスクリーンショットが先に、それより前のものはあとに処理されます。

journal.window.transcripts.screenshot.copy.j4.screenshots = スクリーンショット

journal.window.transcripts.screenshot.copy.j5.screenshot = スクリーンショット

journal.window.transcripts.screenshot.copy.j6.action.set.up.thinking = 思考をセットアップ

journal.window.transcripts.screenshot.copy.j6.thinking.isn.t.set.up.yet = 思考がまだセットアップされていないため、このスクリーンショットのテキストを検索できるようにできません。

journal.window.transcripts.screenshot.copy.j7.the.text.in.this.screenshot.couldn = このスクリーンショットのテキストを検索できるようにできませんでした。スクリーンショットはジャーナルに残ります。

journal.window.transcripts.section.heading.body.context = 関連するからだのデータ

journal.window.transcripts.section.heading.location = 位置情報

journal.window.transcripts.section.heading.transcripts = 文字起こし

journal.window.transcripts.segment.range.entries = { $entries_quantity ->
   *[other] { $range } · 項目{ $entries }件
}

journal.window.transcripts.show.everything = すべて

journal.window.transcripts.show.label = 表示

journal.window.transcripts.show.left.out = { $conversations_quantity ->
   *[other] 話したものか書いたものかジャーナルにはわからないため、{ $everything_start }すべて{ $everything_end }だけに表示される会話が{ $conversations }件あります。
}

journal.window.transcripts.show.messages = メッセージ

journal.window.transcripts.show.transcripts = 文字起こし

journal.window.transcripts.signals.calendar.hidden.count = { $quantity ->
   *[other] この簡易表示では重複を除いたカレンダーの予定{ $count }件が非表示です
}

journal.window.transcripts.signals.calendar.repeated = { $visits_quantity ->
   *[other] { $range } · { $visits }回確認
}

journal.window.transcripts.signals.no = いいえ

journal.window.transcripts.signals.row.accuracy = 精度

journal.window.transcripts.signals.row.button = ボタン

journal.window.transcripts.signals.row.camera = カメラ

journal.window.transcripts.signals.row.camera.resolution = カメラ解像度

journal.window.transcripts.signals.row.charging = 充電中

journal.window.transcripts.signals.row.latest = 最新

journal.window.transcripts.signals.row.latitude = 緯度

journal.window.transcripts.signals.row.level = バッテリー残量

journal.window.transcripts.signals.row.longitude = 経度

journal.window.transcripts.signals.row.microphone = マイク

journal.window.transcripts.signals.row.raw.rows = 生の行

journal.window.transcripts.signals.row.speaker = スピーカー

journal.window.transcripts.signals.row.unique.events = 重複なしのイベント

journal.window.transcripts.signals.row.updates = 更新回数

journal.window.transcripts.signals.row.video.recording = 動画収録

journal.window.transcripts.signals.row.wifi = Wi-Fi

journal.window.transcripts.signals.section.calendar.snapshot = カレンダーのスナップショット

journal.window.transcripts.signals.section.device.capabilities = デバイスの機能

journal.window.transcripts.signals.section.glasses.battery = グラスのバッテリー

journal.window.transcripts.signals.section.location = 位置情報

journal.window.transcripts.signals.yes = はい

journal.window.transcripts.social.alt.none = 代替テキストはありません

journal.window.transcripts.social.alt.prefix = 代替テキスト: { $alt }

journal.window.transcripts.social.article.meta.only = 公開されているのは記事のタイトルと詳細だけです。本文全体は提供されていません。

journal.window.transcripts.social.article.rich.unsupported = この記事のテキストはジャーナルがまだ読めない形式のため、タイトルと詳細だけを取り込みました。

journal.window.transcripts.social.att.missing = アカウントのサーバーから添付ファイルを取得できません

journal.window.transcripts.social.att.pending = 添付ファイルをまだ受信中です

journal.window.transcripts.social.att.unsupported = 非対応の添付ファイルの種類

journal.window.transcripts.social.cw.hide = 非表示にする

journal.window.transcripts.social.cw.note = 内容の注意書き: { $labels }

journal.window.transcripts.social.cw.show = 表示

journal.window.transcripts.social.edited = { $when }に更新

journal.window.transcripts.social.filter.all = すべて

journal.window.transcripts.social.filter.label = BlueskyとAtmosphere

journal.window.transcripts.social.filter.reactions = リアクション

journal.window.transcripts.social.filter.writing = 投稿・返信など

journal.window.transcripts.social.kind.article = Standard.siteの記事

journal.window.transcripts.social.kind.like = いいね

journal.window.transcripts.social.kind.post = Blueskyの投稿

journal.window.transcripts.social.kind.quote = Blueskyの引用

journal.window.transcripts.social.kind.reply = Blueskyの返信

journal.window.transcripts.social.kind.repost = リポスト

journal.window.transcripts.social.liked.by = { $account }がいいねしました

journal.window.transcripts.social.no.text = 本文なし

journal.window.transcripts.social.open.article = 元の記事を開く

journal.window.transcripts.social.open.bluesky = Blueskyで開く

journal.window.transcripts.social.open.current = 現在の投稿を開く

journal.window.transcripts.social.open.local = ジャーナルで表示

journal.window.transcripts.social.open.original = 元の投稿を開く

journal.window.transcripts.social.open.parent = Blueskyで返信先を開く

journal.window.transcripts.social.originally.by = 元の投稿者: { $author }

journal.window.transcripts.social.parent.missing = ジャーナルにない投稿への返信

journal.window.transcripts.social.published.by = 公開元: { $account }

journal.window.transcripts.social.removed.upstream = 元の投稿はあとからアカウントで削除されましたが、ジャーナルはこのコピーを残しています。

journal.window.transcripts.social.reposted.by = { $account }がリポストしました

journal.window.transcripts.social.row.like = 投稿にいいねしました

journal.window.transcripts.social.row.like.author = { $author }の投稿にいいねしました

journal.window.transcripts.social.row.repost = 投稿をリポストしました

journal.window.transcripts.social.row.repost.author = { $author }の投稿をリポストしました

journal.window.transcripts.social.target.newer = この投稿の新しいバージョンがジャーナルにありますが、ここで参照されている元のバージョンは利用できません。

journal.window.transcripts.social.target.redacted = 参照先の投稿はこの表示に含まれていません。

journal.window.transcripts.social.target.unavailable = 参照先の投稿はジャーナルにありません。

journal.window.transcripts.social.thread.heading = スレッド（ジャーナル内に投稿{ $count }件）

journal.window.transcripts.social.trash.note = Blueskyやアカウント側は何も変更されません。削除した項目は、消去したあとも、今後の同期で戻ることはありません。

journal.window.transcripts.social.unliked.upstream = あとからBlueskyでいいねが取り消されましたが、ジャーナルはこの項目を残しています。

journal.window.transcripts.social.unreposted.upstream = あとからBlueskyでリポストが取り消されましたが、ジャーナルはこの項目を残しています。

journal.window.transcripts.social.written.by = 著者: { $byline }

journal.window.transcripts.speaker.chip.maybe.name = { $speaker_name }かも？

journal.window.transcripts.speaker.chip.maybe.owner = 自分かも？

journal.window.transcripts.speaker.chip.probable.name = おそらく{ $speaker_name }

journal.window.transcripts.speaker.chip.probable.owner = おそらく自分

journal.window.transcripts.speaker.chip.voice.number = 声{ $voice_number }

journal.window.transcripts.speaker.copy.action.unavailable = 話者の変更は利用できません

journal.window.transcripts.speaker.copy.already.correct = 設定済み

journal.window.transcripts.speaker.copy.assign.label = 話者を追加

journal.window.transcripts.speaker.copy.change.label = 話者を変更

journal.window.transcripts.speaker.copy.confidence.high = 信頼度: 高

journal.window.transcripts.speaker.copy.confidence.unknown = 信頼度は利用できません

journal.window.transcripts.speaker.copy.correct.busy = 話者ファイルはビジー状態です

journal.window.transcripts.speaker.copy.correct.retry = 話者の変更を再試行

journal.window.transcripts.speaker.copy.hedge.maybe = { $slot1 }かも？

journal.window.transcripts.speaker.copy.hedge.probable = おそらく{ $slot1 }

journal.window.transcripts.speaker.copy.line.changed = この行は表示されたあとで変更されました。再読み込みして現在の内容を確認してください。

journal.window.transcripts.speaker.copy.line.only = この行だけ

journal.window.transcripts.speaker.copy.line.only.body = この回答は声全体ではなく、この行だけのものです。ジャーナルに声を教えたり、知っている声を整理したりするには、{ $slot1 }ページに移動してください。

journal.window.transcripts.speaker.copy.line.only.link = 話者

journal.window.transcripts.speaker.copy.line.owner = ジャーナルはどの人が自分なのかをまだ知らないため、発言を自分のものとして扱えません。

journal.window.transcripts.speaker.copy.line.person = その人は選べません。ほかの人か、知らない人を選んでください。

journal.window.transcripts.speaker.copy.line.refused = その回答を保存できませんでした

journal.window.transcripts.speaker.copy.line.source = この行には誰の発言かの回答を付けられません

journal.window.transcripts.speaker.copy.line.unreadable = ここで誰が話したかについての以前の回答を読み取れないため、今回の回答は保存されませんでした

journal.window.transcripts.speaker.copy.margin.acoustic = 声の一致度: 近い

journal.window.transcripts.speaker.copy.margin.owner = 自分の声との一致度: 近い

journal.window.transcripts.speaker.copy.no.embedding = 声のサンプルは利用できません

journal.window.transcripts.speaker.copy.owner.identity.required = 自分をタグ付けする前にアイデンティティを設定してください

journal.window.transcripts.speaker.copy.owner.name = 自分

journal.window.transcripts.speaker.copy.owner.set = 自分の回答

journal.window.transcripts.speaker.copy.owner.too.close = その声は自分の声に近すぎるため、そこには保存できません

journal.window.transcripts.speaker.copy.owner.unknown.chip = 知らない人

journal.window.transcripts.speaker.copy.picker.empty = ジャーナルにはまだ人がいません

journal.window.transcripts.speaker.copy.picker.guess = ジャーナルの推測に戻す

journal.window.transcripts.speaker.copy.picker.no.results = 該当する人はいません

journal.window.transcripts.speaker.copy.picker.owner = 自分

journal.window.transcripts.speaker.copy.picker.search.placeholder = 人を探す

journal.window.transcripts.speaker.copy.picker.title = 話者を選択

journal.window.transcripts.speaker.copy.picker.unknown = 知らない人

journal.window.transcripts.speaker.copy.propagation.dismiss = 閉じる

journal.window.transcripts.speaker.copy.someone.else = この声を教える…

journal.window.transcripts.speaker.copy.unknown.chip = 不明な声

journal.window.transcripts.speaker.copy.voice.assistive = この番号が出てくるところは、すべて同じ声です（名前は未設定）

journal.window.transcripts.speaker.copy.voice.chip = 声{ $slot1 }

journal.window.transcripts.speaker.copy.voice.named.assistive = 名付けた声と一致します

journal.window.transcripts.speaker.copy.voice.named.count = 発言{ $slot1 }件にこの名前が表示されるようになりました

journal.window.transcripts.speaker.copy.voice.named.one = 発言1件にこの名前が表示されるようになりました

journal.window.transcripts.speaker.copy.voice.scope = この声が出てくるすべての場所

journal.window.transcripts.speaker.copy.voice.scope.note = 元に戻せません

journal.window.transcripts.speaker.line.only.help = この回答は声全体ではなく、この行だけのものです。ジャーナルに声を教えたり、知っている声を整理したりするには、{ $link_start }話者{ $link_end }ページに移動してください。

journal.window.transcripts.speaker.named.sentences = { $sentences_quantity ->
   *[other] 発言{ $sentences }件にこの名前が表示されるようになりました
}

journal.window.transcripts.speaker.offer.action.counted = { $count }行すべてに「{ $person_name }」の名前を付ける

journal.window.transcripts.speaker.offer.action.one = 「{ $person_name }」の名前を付ける

journal.window.transcripts.speaker.offer.action.uncounted = 一致する行に「{ $person_name }」の名前を付ける

journal.window.transcripts.speaker.offer.body.many.lines = { $recordings_quantity ->
   *[other] { $recordings_count }個の録音ファイルで、名前のないほかの{ $lines_count }行がこの声に似ています。すべてに名前を付けると元に戻せず、今後の録音ファイル向けにこの声が保存されます。
}

journal.window.transcripts.speaker.offer.body.one.line = 名前のないほかの1行がこの声に似ています。名前を付けると元に戻せず、今後の録音ファイル向けにこの声が保存されます。

journal.window.transcripts.speaker.offer.body.uncounted = ジャーナル内の名前のないほかの行がこの声に似ています。すべてに名前を付けると元に戻せず、今後の録音ファイル向けにこの声が保存されます。

journal.window.transcripts.speaker.offer.dismiss = この行だけ

journal.window.transcripts.speaker.offer.fold.body = 今日と過去7日間のアクティビティのまとめの文章は、それに合わせて更新されます。それより前のまとめの文章は元のままです。

journal.window.transcripts.speaker.offer.fold.summary = アクティビティのまとめの文章への影響

journal.window.transcripts.speaker.offer.title = この行に「{ $person_name }」のラベルを付けました

journal.window.transcripts.speaker.voice.named.receipt = { $quantity ->
   *[other] { $count }行に「{ $person_name }」の名前を付け、この声を保存しました。過去7日間のアクティビティを更新しています。
}

journal.window.transcripts.speaker.voice.only.action.counted = { $quantity ->
   *[other] { $count }行に名前を付ける
}

journal.window.transcripts.speaker.voice.only.action.uncounted = 一致する行に名前を付ける

journal.window.transcripts.speaker.voice.only.body.counted = { $recordings_quantity ->
   *[other] これは元に戻せません。{ $recordings_count }個の録音ファイルで名前のない{ $lines_count }行に「{ $person_name }」のラベルを付け、今後の録音ファイル向けにこの声を保存します。
}

journal.window.transcripts.speaker.voice.only.body.one.line = これは元に戻せません。名前のない1行に「{ $person_name }」のラベルを付け、今後の録音ファイル向けにこの声を保存します。

journal.window.transcripts.speaker.voice.only.body.uncounted = これは元に戻せません。この声に一致する名前のない行に「{ $person_name }」のラベルを付け、今後の録音ファイル向けにこの声を保存します。

journal.window.transcripts.speaker.voice.only.cancel = キャンセル

journal.window.transcripts.speaker.voice.only.title.counted = { $quantity ->
   *[other] 一致する{ $count }行すべてに「{ $person_name }」の名前を付けますか？
}

journal.window.transcripts.speaker.voice.only.title.uncounted = 一致する行に「{ $person_name }」の名前を付けますか？

journal.window.transcripts.speaker.warning.ambiguous = この区間の話者ラベルの元データがあいまいです

journal.window.transcripts.speaker.warning.unavailable = この区間の話者ラベルは利用できません

journal.window.transcripts.speaker.warning.unreadable = 誰が話したかについての回答を読み取れないため、この区間では誰の名前も表示されていません

journal.window.transcripts.speech.bound.language = 話された言語: { $language }

journal.window.transcripts.speech.origin.override = この録音ファイルのみ変更済み

journal.window.transcripts.speech.provenance.hindi.script.note = { $language }の発話に含まれる英単語は、発音どおりのデーヴァナーガリー文字で表示されます。

journal.window.transcripts.speech.provenance.language = 話された言語: { $language }

journal.window.transcripts.speech.provenance.summary = 文字起こしの詳細

journal.window.transcripts.speech.provenance.timing.segment = 再生すると、この録音ファイルの先頭に移動します。

journal.window.transcripts.speech.provenance.timing.token.starts = 再生すると、各発言の先頭に移動します。

journal.window.transcripts.speech.provenance.timing.word.bounds = 再生すると各発言に移動し、単語単位の時刻も保存されています。

journal.window.transcripts.speech.retarget.cancel = { $current_language }のままにする

journal.window.transcripts.speech.retarget.error.already.analyzed = 変更が届く前にこの録音ファイルの文字起こしが完了したため、文字起こしはそのままです。

journal.window.transcripts.speech.retarget.error.changed = 編集中にこの録音ファイルが変更されました。最新の状態に更新しました。

journal.window.transcripts.speech.retarget.error.missing.original = 元の音声がもう利用できないため、この録音ファイルを更新できません。

journal.window.transcripts.speech.retarget.error.refresh.failed = この録音ファイルの最新状態に更新できませんでした。しばらくしてから、もう一度お試しください。

journal.window.transcripts.speech.retarget.lane.confidential = 音声の文字起こしはコンフィデンシャル処理に設定されています。元の音声は利用できます。

journal.window.transcripts.speech.retarget.lane.disabled = 元の音声は利用できます。音声の文字起こしは現在オフになっているため、オンになるまでこの録音ファイルは待機します。

journal.window.transcripts.speech.retarget.lane.local = 音声の文字起こしはジャーナルのコンピューターに設定されています。元の音声は利用できます。

journal.window.transcripts.speech.retarget.language.label = この録音ファイルの言語

journal.window.transcripts.speech.retarget.saved = この録音ファイルを{ $language }に更新しました。ジャーナルのデフォルトは変更されていません。

journal.window.transcripts.speech.retarget.scope = この録音ファイルのみ変更します。ジャーナルのデフォルトは{ $default_language }のままです。

journal.window.transcripts.speech.retarget.scope.generic = この録音ファイルのみ変更します。ジャーナルのデフォルトは変更されていません。

journal.window.transcripts.speech.retarget.size.note.model.only = { $language }がまだインストールされておらず、{ $language }の自動ダウンロードが許可されている場合、ジャーナルのコンピューターは約{ $model_size }のモデルファイルとローカル音声認識ヘルパーをダウンロードします。

journal.window.transcripts.speech.retarget.size.note.total = { $language }がまだインストールされておらず、{ $language }の自動ダウンロードが許可されている場合、ジャーナルのコンピューターは約{ $total_size }の音声認識ファイルをダウンロードします。

journal.window.transcripts.speech.retarget.size.note.zero.extra = { $language }はすでにジャーナルのコンピューター上にある音声認識ファイルを使うため、追加のダウンロードはありません。

journal.window.transcripts.speech.retarget.source.label = 音声ソース

journal.window.transcripts.speech.retarget.submit = この録音ファイルに{ $language }を使う

journal.window.transcripts.speech.retarget.trigger = この録音ファイルの言語を変更

journal.window.transcripts.speech.wait.downloading.body = ジャーナルのコンピューターが{ $language }の音声認識ファイルをダウンロードしています（{ $total }中{ $received }）。録音ファイルは上で再生でき、準備ができたら自動で文字起こしされます。

journal.window.transcripts.speech.wait.downloading.heading = { $language }の音声認識ファイルを待っています

journal.window.transcripts.speech.wait.downloading.preparing = ジャーナルのコンピューターが{ $language }の音声認識ファイルを準備しています。録音ファイルは上で再生でき、準備ができたら自動で文字起こしされます。

journal.window.transcripts.speech.wait.downloading.received.only = ジャーナルのコンピューターが{ $language }の音声認識ファイルをダウンロードしています（{ $received }ダウンロード済み）。録音ファイルは上で再生でき、準備ができたら自動で文字起こしされます。

journal.window.transcripts.speech.wait.failed.body = ジャーナルのコンピューター上で{ $language }のセットアップが中断されました。文字起こし設定を開いて再試行してください。

journal.window.transcripts.speech.wait.failed.heading = { $language }の音声認識ファイルを準備できませんでした

journal.window.transcripts.speech.wait.hosted.unavailable.body.can.local = この録音ファイルはジャーナルに残り、外部には送信されません。{ $language }をジャーナルのコンピューターで文字起こしするには、思考ページで「サービス上で音声を文字起こし」をオフにしてください。

journal.window.transcripts.speech.wait.hosted.unavailable.body.no.local = コンフィデンシャル処理では{ $language }を文字起こしできないため、この録音ファイルはジャーナルに残り、外部には送信されません。

journal.window.transcripts.speech.wait.hosted.unavailable.heading = コンフィデンシャル処理では{ $language }の文字起こしに対応していません

journal.window.transcripts.speech.wait.lane.disabled.body = この録音ファイルはジャーナルに残ります。音声の文字起こし方法を選ぶには、文字起こし設定か思考ページを確認してください。

journal.window.transcripts.speech.wait.lane.disabled.heading = 音声の文字起こしが有効になっていません

journal.window.transcripts.speech.wait.low.disk.body = { $language }の音声認識ファイルをインストールするには約{ $required }の空き容量が必要です（現在の空き容量: { $free }）。そのコンピューターで空き容量を増やしてから、文字起こし設定で再試行してください。

journal.window.transcripts.speech.wait.low.disk.heading = ジャーナルのコンピューターに十分な空き容量がありません

journal.window.transcripts.speech.wait.manual.body = このジャーナルでは音声認識パックの自動ダウンロードがオフです。この録音ファイルを文字起こしするには、文字起こし設定で{ $language }をインストールしてください。

journal.window.transcripts.speech.wait.manual.heading = { $language }の音声認識ファイルを待っています

journal.window.transcripts.speech.wait.metered.body = ジャーナルのコンピューターは従量制課金接続のため、{ $language }のダウンロードを一時停止しています。定額制のネットワークに接続すると開始されます。文字起こし設定から手動で開始することもできます。

journal.window.transcripts.speech.wait.metered.heading = 定額制の接続を待っています

journal.window.transcripts.speech.wait.missing.original.purged = 元の音声がジャーナルにないため、この録音ファイルを文字起こしできません。

journal.window.transcripts.speech.wait.missing.original.purged.heading = 元の音声は利用できません

journal.window.transcripts.speech.wait.missing.original.trash = この録音ファイルの元の音声はゴミ箱にあります。文字起こしするには、先にゴミ箱から復元してください。

journal.window.transcripts.speech.wait.missing.original.trash.heading = 元の音声はゴミ箱にあります

journal.window.transcripts.speech.wait.not.offered.yet.body = この録音ファイルはジャーナルに残ります。待機中は、文字起こしのために外部へ送信されることはありません。{ $language }の文字起こしがジャーナルで使えるようになると、自動で文字起こしされます。別の言語が話されている場合は、下でその言語を選んでください。

journal.window.transcripts.speech.wait.not.offered.yet.heading = { $language }の文字起こしを待っています

journal.window.transcripts.speech.wait.offline.body = { $language }のダウンロードは、ジャーナルのコンピューターがupdates.solstone.appに接続できなかったため一時停止中です（{ $saved }保存済み）。自動で再試行します。

journal.window.transcripts.speech.wait.offline.body.zero.saved = { $language }のダウンロードは、ジャーナルのコンピューターがupdates.solstone.appに接続できなかったため一時停止中です。自動で再試行します。

journal.window.transcripts.speech.wait.offline.heading = { $language }のダウンロードの再試行待ち

journal.window.transcripts.speech.wait.suppressed.body = このジャーナルでは{ $language }が外されたかキャンセルされました。この録音ファイルを文字起こしするには文字起こし設定でインストールするか、下でこの録音ファイル用に別の言語を選んでください。

journal.window.transcripts.speech.wait.suppressed.heading = このジャーナルでは{ $language }の音声認識ファイルがオフです

journal.window.transcripts.speech.wait.target.unsupported.body = この録音ファイルはジャーナルに残ります。下でこの録音ファイル用に別の言語を選ぶか、対応するコンピューターにジャーナルを移動できます。

journal.window.transcripts.speech.wait.target.unsupported.heading = ジャーナルのコンピューターは{ $language }をローカルで文字起こしできません

journal.window.transcripts.speech.wait.unknown.body = ジャーナルのコンピューター上で{ $language }のローカル状態を現在読み取れません。状態を確認できるまで、この録音ファイルはジャーナルに残ります。

journal.window.transcripts.speech.wait.unknown.heading = { $language }の音声認識ファイルを確認できませんでした

journal.window.transcripts.speech.wait.unsupported.language.body = この録音ファイルはジャーナルに残り、外部には送信されません。下でこの録音ファイル用に別の言語を選べます。

journal.window.transcripts.speech.wait.unsupported.language.heading = { $language }の文字起こしは利用できません

journal.window.transcripts.speech.wait.verifying.body = ジャーナルのコンピューターは、この録音ファイルを文字起こしする前にダウンロードを検証しています。

journal.window.transcripts.speech.wait.verifying.heading = { $language }の音声認識ファイルを確認中

journal.window.transcripts.state.action.move.to.trash = 区間をゴミ箱へ移動

journal.window.transcripts.state.action.open.backup = バックアップの状態を開く

journal.window.transcripts.state.empty.image.desc = ジャーナルはこの写真を確認しましたが、追加する詳細は見つかりませんでした。

journal.window.transcripts.state.empty.no.audio.desc = この音声ファイルには再生できる音がないため、再試行しても解決しません。

journal.window.transcripts.state.empty.no.frames.desc = この画面メディアには読み取れる画像がないため、再試行しても解決しません。

journal.window.transcripts.state.empty.no.speech.desc = ジャーナルはこの録音ファイルを確認しましたが、発話は見つかりませんでした。

journal.window.transcripts.state.empty.other.desc = ジャーナルはこの区間を確認しましたが、追加するものは見つかりませんでした。

journal.window.transcripts.state.empty.screen.desc = ジャーナルはこの画面メディアを確認しましたが、説明できるものは見つかりませんでした。

journal.window.transcripts.state.failed.final.audio.desc = 音声ファイルが破損しているため、再試行しても解決しません。

journal.window.transcripts.state.failed.final.audio.part = この区間の音声の一部を文字起こしできませんでした。ジャーナルは再試行しません。

journal.window.transcripts.state.failed.final.exhausted.desc = 繰り返し試しましたが、この区間を処理できませんでした。

journal.window.transcripts.state.failed.final.no.audio.stream.desc = このファイルには音声トラックがないため、再試行しても解決しません。

journal.window.transcripts.state.failed.final.other.desc = このファイルは破損しているため、再試行しても解決しません。

journal.window.transcripts.state.failed.final.screen.desc = 画面メディアファイルが破損しているため、再試行しても解決しません。

journal.window.transcripts.state.failed.final.screen.part = この区間で画面に表示されていた内容の一部について、説明を作成できませんでした。ジャーナルは再試行しません。

journal.window.transcripts.status.text.hide.location.segments = 位置情報の区間を非表示

journal.window.transcripts.status.text.raw.json = 生の{ $slot1 }

journal.window.transcripts.status.text.screen.image = 画面の画像

journal.window.transcripts.status.text.untitled.event = 無題の予定

journal.window.transcripts.stretch.copy.backwards.the.end.has.to.be.after = 終了は開始より後である必要があります。

journal.window.transcripts.stretch.copy.button.delete.a.stretch.of.time = 時間帯を削除

journal.window.transcripts.stretch.copy.checking.checking.what.s.in.your.journal = ジャーナルにあるその時間帯のものを確認しています…

journal.window.transcripts.stretch.copy.emptyleft.nothing.from.that.time.can.go = その時間帯のもので、ゴミ箱へ移動できるものはありません。

journal.window.transcripts.stretch.copy.emptynone.your.journal.has.nothing.from.that = その時間帯のものはジャーナルにありません。

journal.window.transcripts.stretch.copy.failed.couldn.t.check.what.s.in = ジャーナルにあるその時間帯のものを確認できませんでした。

journal.window.transcripts.stretch.copy.from.from = 開始

journal.window.transcripts.stretch.copy.heading.this.segment.is.in.the.trash = この区間はゴミ箱にあります

journal.window.transcripts.stretch.copy.message.it.s.back.in.your.journal = ジャーナルに戻りました。

journal.window.transcripts.stretch.copy.message.it.s.still.moving.into.the = まだゴミ箱へ移動中です。完了したら、ゴミ箱からもう一度お試しください。

journal.window.transcripts.stretch.copy.message.nothing.from.that.time.could.go = その時間帯のもので、ゴミ箱へ移動できるものはありませんでした。

journal.window.transcripts.stretch.copy.message.part.of.it.comes.from.an = 一部は、ゴミ箱にあるインポートに含まれるものです。先にそちらを復元してください。

journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be = 一部は移動できず、まだジャーナルに残っています。残りを移動するには、この時間帯をもう一度削除してください。

journal.window.transcripts.stretch.copy.retry.try.again = 再試行

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that = 復元できませんでした

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that.yet = まだ復元できませんでした

journal.window.transcripts.stretch.copy.title.nothing.was.moved = 何も移動されませんでした

journal.window.transcripts.stretch.copy.to.to = 終了

journal.window.transcripts.stretch.copy.toolong.choose.days.or.less = 31日以内の期間を選んでください。

journal.window.transcripts.stretch.copy.waits.rest = インポートまたは別の削除が実行中のため、一部はまだジャーナルに残っています。完了したら、この時間帯をもう一度削除してください。

journal.window.transcripts.stretch.delete.start.label = { $day }から始まる時間帯を削除

journal.window.transcripts.stretch.receipt.erase.range = { $date_range }をジャーナルから消去しました

journal.window.transcripts.stretch.receipt.erase.when = { $when ->
    [today] 復元しない限り今日消去されます。
    [tomorrow] 復元しない限り明日消去されます。
   *[date] 復元しない限り{ $erase_day }に消去されます。
}

journal.window.transcripts.stretch.receipt.move.range = { $date_range }をゴミ箱へ移動しました

journal.window.transcripts.stretch.receipt.recover.range = { $date_range }を復元しました

journal.window.transcripts.stretch.removed.erase.when = { $when ->
    [today] 復元しない限り今日消去されます。
    [tomorrow] 復元しない限り明日消去されます。
   *[date] 復元しない限り{ $erase_day }に消去されます。
}

journal.window.transcripts.stretch.removed.range.and.when = { $when ->
    [today] { $date_range }のすべてと一緒に移動したため、元に戻せるのもすべて一緒の場合のみです。復元しない限り今日消去されます。
    [tomorrow] { $date_range }のすべてと一緒に移動したため、元に戻せるのもすべて一緒の場合のみです。復元しない限り明日消去されます。
   *[date] { $date_range }のすべてと一緒に移動したため、元に戻せるのもすべて一緒の場合のみです。復元しない限り{ $erase_day }に消去されます。
}

journal.window.transcripts.tab.names = 名前

journal.window.transcripts.tab.screen.text = 画面のテキスト

journal.window.transcripts.tab.signals = シグナル

journal.window.transcripts.tab.transcript = 文字起こし

journal.window.transcripts.terminal.empty = このターミナルの項目にはテキストがありません。

journal.window.transcripts.text.loading.body.context = 関連するからだのデータを読み込んでいます…

journal.window.transcripts.text.loading.screen.entries = 画面の項目を読み込んでいます…

journal.window.transcripts.text.loading.segment = 区間を読み込んでいます…

journal.window.transcripts.text.loading.this.day = この日を読み込んでいます…

journal.window.transcripts.timeline.day.range = この日のタイムライン（{ $start_time }～{ $end_time }）

journal.window.transcripts.timeline.detail.range = 詳細タイムライン（{ $start_time }～{ $end_time }）

journal.window.transcripts.timeline.duration.minute = { $quantity ->
   *[other] { $minutes }分
}

journal.window.transcripts.timeline.midnight = 0時

journal.window.transcripts.timeline.segment.accessible = 区間{ $details }

journal.window.transcripts.timeline.segment.start = 区間:{ $slot1 }{ $time }

journal.window.transcripts.tooltip.close.esc = 閉じる（Esc）

journal.window.transcripts.tooltip.delete.segment = 区間を削除

journal.window.transcripts.tooltip.drag.to.adjust.end = ドラッグして終了を調整

journal.window.transcripts.tooltip.drag.to.adjust.start = ドラッグして開始を調整

journal.window.transcripts.tooltip.next.frame.right.arrow = 次の画像（右矢印）

journal.window.transcripts.tooltip.previous.frame.left.arrow = 前の画像（左矢印）

journal.window.transcripts.transaction.failed = ジャーナルはこれらの取引を要約できませんでした。

journal.window.transcripts.transaction.mixed = 一部の取引は時刻が不明です

journal.window.transcripts.transaction.retry = これらの取引を読み込めませんでした。再試行するには、詳細を閉じて開き直してください。

journal.window.transcripts.transaction.rows = 取引の詳細

journal.window.transcripts.transaction.source = Lunch Money

journal.window.transcripts.transaction.summary = 生成された要約

journal.window.transcripts.transaction.waiting = ジャーナルはまだこれらの取引を要約していません。

journal.window.transcripts.trash.copy.back.back = 戻る

journal.window.transcripts.trash.copy.busy.this.is.already.being.moved.or = すでに移動または消去の処理中です。1分後に再読み込みして確認してください。

journal.window.transcripts.trash.copy.cancel.cancel = キャンセル

journal.window.transcripts.trash.copy.delete.delete = 削除

journal.window.transcripts.trash.copy.done.done = 完了

journal.window.transcripts.trash.copy.eraseimporting.this.wasn.t.erased.because.it = まだインポート中のため消去されませんでした。完了したら、もう一度お試しください。

journal.window.transcripts.trash.copy.eraseother.this.wasn.t.erased.try.again = 消去されませんでした。もう一度お試しください。

journal.window.transcripts.trash.copy.importing.this.wasn.t.moved.because.it = まだインポート中のため移動されませんでした。完了したら、もう一度お試しください。

journal.window.transcripts.trash.copy.message.it.may.already.be.back.in = すでにジャーナルに戻っている可能性があります。再読み込みして確認してください。

journal.window.transcripts.trash.copy.message.it.may.already.be.erased.reload = すでに消去されている可能性があります。再読み込みして確認してください。

journal.window.transcripts.trash.copy.message.it.may.already.be.in.the = すでにゴミ箱に入っている可能性があります。再読み込みして確認してください。

journal.window.transcripts.trash.copy.message.it.s.back.in.your.journal = ジャーナルに戻りました。

journal.window.transcripts.trash.copy.message.it.s.in.the.trash.you = ゴミ箱にあります。そこから再試行できます。

journal.window.transcripts.trash.copy.message.it.s.still.in.the.trash = まだゴミ箱にあります。そこから再試行できます。

journal.window.transcripts.trash.copy.message.it.s.still.in.your.journal = まだジャーナルにあります。

journal.window.transcripts.trash.copy.message.they.may.already.be.back.in = すでにジャーナルに戻っている可能性があります。再読み込みして確認してください。

journal.window.transcripts.trash.copy.message.they.may.already.be.erased.reload = すでに消去されている可能性があります。再読み込みして確認してください。

journal.window.transcripts.trash.copy.message.they.may.already.be.in.the = すでにゴミ箱に入っている可能性があります。再読み込みして確認してください。

journal.window.transcripts.trash.copy.message.they.re.back.in.your.journal = ジャーナルに戻りました。

journal.window.transcripts.trash.copy.message.they.re.still.in.the.trash = まだゴミ箱にあります。そこから再試行できます。

journal.window.transcripts.trash.copy.opentrash.open.trash = ゴミ箱を開く

journal.window.transcripts.trash.copy.other.this.wasn.t.moved.try.again = 移動されませんでした。もう一度お試しください。

journal.window.transcripts.trash.copy.recover.recover = 復元

journal.window.transcripts.trash.copy.select.select = 選択

journal.window.transcripts.trash.copy.selectall.select.all = すべてを選択

journal.window.transcripts.trash.copy.title.couldn.t.erase.those = 消去できませんでした

journal.window.transcripts.trash.copy.title.couldn.t.move.that.to.the = ゴミ箱へ移動できませんでした

journal.window.transcripts.trash.copy.title.couldn.t.move.those.to.the = ゴミ箱へ移動できませんでした

journal.window.transcripts.trash.copy.title.couldn.t.recover.those = 復元できませんでした

journal.window.transcripts.trash.copy.title.moved.to.the.trash = ゴミ箱へ移動しました

journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer = ジャーナルから応答がありませんでした

journal.window.transcripts.trash.copy.waits.erase = インポートまたは別の削除がまだ実行中のため消去されませんでした。完了したら、もう一度お試しください。

journal.window.transcripts.trash.copy.waits.move = インポートまたは別の削除がまだ実行中のため移動されませんでした。完了したら、もう一度お試しください。

journal.window.transcripts.trash.receipt.erase.none.help = { $remaining_quantity ->
   *[other] 下の一覧かゴミ箱で探してください。
}

journal.window.transcripts.trash.receipt.erase.partial.help = { $remaining_quantity ->
   *[other] 残りは消去されませんでした。下の一覧かゴミ箱で探してください。
}

journal.window.transcripts.trash.receipt.keep.remaining = { $remaining_quantity ->
   *[other] { $remaining }個はまだジャーナルにあり、下に印が付いています。
}

journal.window.transcripts.trash.receipt.marked.remaining = { $remaining_quantity ->
   *[other] { $remaining }個は移動できず、まだジャーナルにあり、下に印が付いています。
}

journal.window.transcripts.trash.receipt.partial.erase = { $processed_quantity ->
   *[other] { $segments_quantity ->
       *[other] { $segments }個中{ $processed }個を消去しました
    }
}

journal.window.transcripts.trash.receipt.partial.move = { $processed_quantity ->
   *[other] { $segments_quantity ->
       *[other] { $segments }個中{ $processed }個をゴミ箱へ移動しました
    }
}

journal.window.transcripts.trash.receipt.partial.recovery = { $processed_quantity ->
   *[other] { $segments_quantity ->
       *[other] { $segments }個中{ $processed }個を復元しました
    }
}

journal.window.transcripts.trash.receipt.recovery.partial.help = { $remaining_quantity ->
   *[other] ほかはまだゴミ箱にあります。そこから再試行できます。
}

journal.window.transcripts.trash.receipt.segment.erase.failed = その区間を消去できませんでした

journal.window.transcripts.trash.receipt.segment.erase.when = { $when ->
    [today] 復元しない限り、今日消去されます。
    [tomorrow] 復元しない限り、明日消去されます。
   *[date] 復元しない限り、{ $erase_day }に消去されます。
}

journal.window.transcripts.trash.receipt.segment.erased = 区間をジャーナルから消去しました

journal.window.transcripts.trash.receipt.segment.recovered = 区間を復元しました

journal.window.transcripts.trash.receipt.segment.recovery.failed = その区間を復元できませんでした

journal.window.transcripts.trash.receipt.segments.erase.when = { $when ->
    [today] 復元しない限り、今日消去されます。
    [tomorrow] 復元しない限り、明日消去されます。
   *[date] 復元しない限り、{ $erase_day }に消去されます。
}

journal.window.transcripts.trash.receipt.segments.erased = { $segments_quantity ->
   *[other] 区間{ $segments }個をジャーナルから消去しました
}

journal.window.transcripts.trash.receipt.segments.moved = { $segments_quantity ->
   *[other] 区間{ $segments }個をゴミ箱へ移動しました
}

journal.window.transcripts.trash.receipt.segments.recovered = { $segments_quantity ->
   *[other] 区間{ $segments }個を復元しました
}

journal.window.transcripts.trash.selection.count = { $segments_quantity ->
   *[other] { $segments }個を選択中
}

journal.window.transcripts.trash.selection.range = { $start_time }～{ $end_time }

journal.window.transcripts.visible.text.an.earlier.audio.copy.attempt.had = 以前の音声コピーの試行で問題が発生しました。

journal.window.transcripts.visible.text.analysis.errored.for.this.segment = この区間の分析でエラーが発生しました

journal.window.transcripts.visible.text.analysis.request.failed = 分析リクエストに失敗しました

journal.window.transcripts.visible.text.audio = 音声

journal.window.transcripts.visible.text.audio.may.be.incomplete.for.this = この区間の音声は不完全な可能性があります。

journal.window.transcripts.visible.text.audio.variant2 = 音声:

journal.window.transcripts.visible.text.body.context = 関連するからだのデータ

journal.window.transcripts.visible.text.body.data.present = からだのデータがあります。

journal.window.transcripts.visible.text.day = 日

journal.window.transcripts.visible.text.day.rhythm = 1日のリズム

journal.window.transcripts.visible.text.detail = 詳細

journal.window.transcripts.visible.text.import = インポート

journal.window.transcripts.visible.text.loading.screen.entries = 画面の項目を読み込んでいます…

journal.window.transcripts.visible.text.loading.this.day = この日を読み込んでいます…

journal.window.transcripts.visible.text.location.for.this.day.couldn.t = この日の位置情報を読み込めませんでした。

journal.window.transcripts.visible.text.no.body.context.in.this.window = この時間帯に関連するからだのデータはありません。

journal.window.transcripts.visible.text.nothing.in.this.range = この範囲には何もありません

journal.window.transcripts.visible.text.now = 今

journal.window.transcripts.visible.text.pages = ページ:

journal.window.transcripts.visible.text.rendering.screen.entries = 画面の項目を表示しています…

journal.window.transcripts.visible.text.screen = 画面

journal.window.transcripts.visible.text.screen.variant2 = 画面:

journal.window.transcripts.visible.text.show.fewer.entries = 表示する項目を減らす

journal.window.transcripts.visible.text.show.full.output = 出力をすべて表示

journal.window.transcripts.visible.text.show.less.output = 出力を折りたたむ

journal.window.transcripts.visible.text.sleep = 睡眠

journal.window.transcripts.visible.text.still.working = まだ処理しています…

journal.window.transcripts.visible.text.transcripts = 文字起こし

journal.window.transcripts.visible.text.warning.details.unavailable = 警告の詳細は利用できません

journal.window.transcripts.visible.text.workout = ワークアウト

journal.window.transcripts.visible.text.your.browser.does.not.support.audio = お使いのブラウザは音声に対応していません。

journal.window.transcripts.warning.audio.source = { $detail } ソース: { $source_file }

journal.window.transcripts.warning.detail.label = 警告

journal.window.transcripts.warning.file.unknown = 不明なファイル

journal.window.transcripts.warning.processing.count = { $warnings_quantity ->
   *[other] 処理中の警告{ $warnings }件
}

journal.window.transcripts.warning.time.unknown = 時刻不明

journal.window.transcripts.window.explanation.audio.may.be.incomplete.for.this = この区間の音声は不完全な可能性があります。

journal.window.transcripts.window.explanation.body.context.unavailable.for.this.day = この日の時間帯の関連するからだのデータは利用できません。

journal.window.transcripts.window.explanation.body.data.present.for.this.day = この日のからだのデータがあります。

journal.window.transcripts.window.explanation.body.during.this.hour = この時間のからだのデータ

journal.window.transcripts.window.explanation.body.during.this.segment = この区間のからだのデータ

journal.window.transcripts.window.explanation.failed.to.fetch.ranges = 範囲の取得に失敗しました

journal.window.transcripts.window.explanation.no.compact.body.context.in.this = この日の時間帯に簡易版の関連するからだのデータはありません。

journal.window.transcripts.window.explanation.photos.and.button.presses = 写真とボタン操作

journal.window.transcripts.window.explanation.this.segment.holds.location.only = この区間には位置情報のみが入っています。

journal.window.map.place.reload = この場所を再読み込み

journal.window.map.place.saved.unavailable = 保存しました。ジャーナルはこの場所をもう一度開けませんでした。

journal.window.map.response.places.unavailable = ジャーナルが場所の一覧を読み取れなかったため、どの場所を非表示にしたかを地図が判別できません。

journal.window.map.search.unmatched = ジャーナルは、その検索結果に合う地点を地図上で1つに絞り込めませんでした。この日の全体を表示しています。

journal.window.search.hit.also = ほかに{ $times }

journal.window.search.hit.also.more = { $quantity ->
   *[other] さらに{ $count }件
}

journal.window.search.status.none.transactions = 一致する取引はありませんでした。

journal.window.search.transactions.everything = すべてを検索

journal.window.transcripts.folder.group.all = すべて{ $extensions }

journal.window.transcripts.folder.group.files = { $files_quantity ->
   *[other] ファイル{ $files }個
}

journal.window.transcripts.folder.group.mostly = 主に{ $extensions }

journal.window.transcripts.folder.group.moved = { $files_quantity ->
   *[other] { $from }から{ $folder }へファイル{ $files }個
}

journal.window.transcripts.folder.group.place = { $files_quantity ->
   *[other] { $folder }のファイル{ $files }個
}

journal.window.transcripts.folder.group.show = ファイルを表示

journal.window.transcripts.folder.group.subfolders = { $more_quantity ->
   *[other] { $folders }、ほかフォルダ{ $more }個
}

journal.window.transcripts.folder.verb.lastchanged = 最終変更

journal.window.transcripts.folder.verb.moved = 移動

journal.window.transcripts.social.kind.whitewind.article = WhiteWindの記事

journal.window.search.hit.also.matched = ここで一致したほかの項目: { $kinds }
