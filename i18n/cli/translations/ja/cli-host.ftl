journal.cli.check.disk.error = { $path }の空き容量を検証できませんでした: { $message }

journal.cli.check.disk.free = { $path }の空き容量は{ $gb } GBです (20 GB必要)

journal.cli.check.disk.low = ジャーナルとローカルモデルには20 GB以上の空き容量が必要です。{ $path }の空き容量は{ $gb } GBです

journal.cli.check.disk.overflow = 空き容量の値がオーバーフローしました

journal.cli.check.feedback = このコンピューターの判定結果が誤っていると思いますか？ パッチを歓迎します: { $url }

journal.cli.check.gpu.absent = 使えるGPUが見つかりませんでした。同梱のローカルモデルにはハードウェアGPUが必要です

journal.cli.check.gpu.absent.linux = 使えるGPUが見つかりませんでした。同梱のローカルモデルには6 GB以上のハードウェアGPUが必要です

journal.cli.check.gpu.cuda.integrity = CUDAランタイムの整合性エラー

journal.cli.check.gpu.low.linux = GPU { $gpu }のメモリは{ $gb } GBです。同梱のローカルモデルには6 GB以上が必要です

journal.cli.check.gpu.low.windows = GPU { $gpu }のメモリは{ $gb } GBです。同梱のローカルモデルには6 GB以上が必要です

journal.cli.check.gpu.nvidia = { $gb } GBのNVIDIA GPU

journal.cli.check.gpu.nvidia.cpu = { $gb } GBのNVIDIA GPUです。このコンピューターでは、モデルはGPUで、文字起こしはCPUで動作します

journal.cli.check.gpu.nvidia.low = NVIDIA GPUのメモリは{ $gb } GBです。同梱のローカルモデルには6 GB以上が必要です

journal.cli.check.gpu.nvidia.unknown = NVIDIA GPUを検出しましたが、メモリ容量を読み取れませんでした。GPUの準備状況は不明です

journal.cli.check.gpu.readiness.unknown = GPUの準備状況を判定できませんでした: { $error }

journal.cli.check.gpu.render.permission = { $path }の下にGPUレンダーノードがありますが、お使いのアカウントでは開けません。`{ $repair }`でrenderグループに追加し、コンピューターを再起動してから、もう一度`{ $command }`を実行してください

journal.cli.check.gpu.unified = { $gb } GBのNVIDIA GPU (ユニファイドメモリ)

journal.cli.check.gpu.unified.cpu = { $gb } GBのNVIDIA GPU (ユニファイドメモリ)です。このコンピューターでは、モデルはGPUで、文字起こしはCPUで動作します

journal.cli.check.gpu.unknown = GPUメモリを読み取れませんでした。ローカル思考には6 GB以上が必要です

journal.cli.check.gpu.vulkan = { $gb } GBのVulkan GPU { $gpu }

journal.cli.check.gpu.vulkan.cpu = { $gb } GBのVulkan GPU { $gpu }です。このコンピューターでは、モデルはGPUで、文字起こしはCPUで動作します

journal.cli.check.gpu.vulkan.incomplete = NVIDIA GPUが見つからず、Vulkanのプローブも完了しませんでした。GPUの準備状況は不明です

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = ディスク

journal.cli.check.label.gpu = GPU

journal.cli.check.label.memory = メモリ

journal.cli.check.label.platform = プラットフォーム

journal.cli.check.label.ram = RAM

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [ブロック]

journal.cli.check.marker.ok = [OK]

journal.cli.check.marker.unknown = [不明]

journal.cli.check.marker.warn = [警告]

journal.cli.check.memory.available = 全体のメモリは十分ですが、現在空いているのは{ $gb } GBだけです。ローカルモデルを読み込む前に、いくつかのアプリを閉じてください

journal.cli.check.memory.eligible = メモリは{ $gb } GBあり、最小要件の16 GBを満たしています

journal.cli.check.memory.minimum = Apple Siliconでは、同梱のローカルモデルに16 GB以上のメモリが必要です (このMacは{ $gb } GBです)

journal.cli.check.memory.unknown = 利用可能なメモリを検証できませんでした

journal.cli.check.overall.blocked = 準備ができていません。このコンピューターでは、同梱のローカルモデルをまだ実行できません。

journal.cli.check.overall.ready = 準備ができました。次はジャーナルをインストールします: { $file }を参照してください

journal.cli.check.overall.warning = おおむね準備ができています (上の警告を確認してください)。ジャーナルをインストールできます: { $file }を参照してください

journal.cli.check.platform.apple = Apple Silicon macOS (arm64)

journal.cli.check.platform.intel = Intel Macには対応していません。Apple Silicon Macを使うか、対応しているLinux上でジャーナルを実行してください。

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch }では同梱のローカルモデルをまだ実行できません。対応プラットフォームはapple silicon macos、x86_64/aarch64 linux、x86_64/aarch64 windowsです。

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = システムメモリ{ $gb } GBは少なめです。8 GB以上をおすすめします

journal.cli.check.ram.total = システムメモリ{ $gb } GB

journal.cli.check.ram.unknown = システムメモリを検証できませんでした

journal.cli.check.title = { $command }: このコンピューターで、同梱のローカルモデルとともにジャーナルを実行できますか？

journal.cli.depict.admission = ジャーナルのプロセスの受け入れ判定に失敗しました: { $detail }

journal.cli.depict.admission.binding.mismatch = 起動時のインストールの紐付けが一致しません

journal.cli.depict.admission.birth.invalid = { $linux }のプロセスの起動情報に形式が正しくない{ $boot }があります

journal.cli.depict.admission.birth.position = { $linux }のプロセスの起動情報に形式が正しくない{ $boot }があります ({ $line }行目、{ $column }列目)

journal.cli.depict.admission.byte.count = 起動時のパイプが無効なバイト数を返しました

journal.cli.depict.admission.cleanup.pending = 前回の起動の{ $io }クリーンアップが未完了のままです

journal.cli.depict.admission.commit.mismatch = 起動時の受け入れ判定コミットが一致しません

journal.cli.depict.admission.deadline.elapsed = 起動の期限が過ぎました

journal.cli.depict.admission.deadline.invalid = { $windows }の起動期限が切れているか無効です

journal.cli.depict.admission.descriptor.encoding = { $unicode }ではない{ $windows }の起動記述子

journal.cli.depict.admission.descriptor.size = { $windows }の起動記述子が大きすぎます

journal.cli.depict.admission.endpoint = 無効な起動エンドポイント

journal.cli.depict.admission.entry.hosted = ホスト側エントリにインストールされたタスク

journal.cli.depict.admission.entry.mismatch = 起動バリアントまたはインストールされたアクションが一致しません

journal.cli.depict.admission.frame.size = 無効な起動フレームサイズ

journal.cli.depict.admission.grant.access = 起動ハンドルのアクセス権または種類が許可内容と一致しません

journal.cli.depict.admission.grant.disk = 起動時の許可対象がディスクファイルではありません

journal.cli.depict.admission.grant.duplicate = 起動ハンドルまたは許可の種類が重複しています

journal.cli.depict.admission.grant.ordinary = 起動時の許可対象が通常のディスクファイルではありません

journal.cli.depict.admission.guard.duplicate = インストールの保護: 重複したアイデンティティの保護{ $field }

journal.cli.depict.admission.guard.encoding = { $unicode }ではないインストールの保護

journal.cli.depict.admission.guard.invalid = インストールの保護: 無効なアイデンティティの保護{ $field }

journal.cli.depict.admission.guard.mismatch = 起動時の保護タプルが継承された保護と異なります

journal.cli.depict.admission.guard.missing = インストールの保護: アイデンティティの保護フィールドが不完全です

journal.cli.depict.admission.handle.invalid = 無効な引き継ぎハンドル

journal.cli.depict.admission.identity.io.local.folder = { $local_data }の既知のフォルダを解決できませんでした: { $error }

journal.cli.depict.admission.identity.io.marker.clone = 引き継ぎのマーカーを複製できませんでした: { $error }

journal.cli.depict.admission.identity.io.marker.read = 引き継ぎのマーカーを読み取れませんでした: { $error }

journal.cli.depict.admission.identity.io.marker.stat = 引き継ぎのマーカーの情報を取得できませんでした: { $error }

journal.cli.depict.admission.identity.io.namespace.read = 名前空間ディレクトリを読み取れませんでした: { $error }

journal.cli.depict.admission.identity.io.owner.open = アカウントのディレクトリを開けませんでした: { $error }

journal.cli.depict.admission.identity.io.record.read = アイデンティティのレコードを読み取れませんでした: { $error }

journal.cli.depict.admission.identity.io.record.stat = アイデンティティのレコードの情報を取得できませんでした: { $error }

journal.cli.depict.admission.identity.io.root = ルートを正規化できませんでした: { $error }

journal.cli.depict.admission.identity.io.storage.attrs = ストレージの属性を問い合わせられませんでした: { $error }

journal.cli.depict.admission.identity.io.storage.file = ストレージのファイルを開けませんでした: { $error }

journal.cli.depict.admission.identity.io.storage.identity = ストレージのアイデンティティを問い合わせられませんでした: { $error }

journal.cli.depict.admission.identity.io.storage.lock = アイデンティティのストレージをロックできませんでした: { $error }

journal.cli.depict.admission.identity.io.storage.open = ストレージディレクトリを開けませんでした: { $error }

journal.cli.depict.admission.identity.local.encoding = { $local_data }の既知のフォルダが有効な{ $utf }ではありません

journal.cli.depict.admission.identity.marker.content = 引き継ぎのマーカーの内容が無効です

journal.cli.depict.admission.identity.marker.missing = コミット済みのレコードに引き継ぎのマーカーがありません

journal.cli.depict.admission.identity.marker.orphan = 対応する項目のない引き継ぎのマーカー

journal.cli.depict.admission.identity.marker.size = 引き継ぎのマーカーのサイズが無効です

journal.cli.depict.admission.identity.namespace.child = 不明な名前空間の子要素

journal.cli.depict.admission.identity.owner.poisoned = 所有コーディネーターは破損扱いです

journal.cli.depict.admission.identity.path.device = { $windows }の逐語的パスおよびデバイスパスは受け入れられません

journal.cli.depict.admission.identity.path.encoding = { $windows }のパスが有効な{ $utf }ではありません

journal.cli.depict.admission.identity.path.escape = { $windows }のパスが絶対ルートの外に出ています

journal.cli.depict.admission.identity.path.nul = { $windows }のパスに途中の{ $nul }が含まれています

journal.cli.depict.admission.identity.path.relative = { $windows }のパスは完全修飾パスでなければなりません

journal.cli.depict.admission.identity.path.server = { $windows }の{ $unc }パスにサーバー名がありません

journal.cli.depict.admission.identity.path.share = { $windows }の{ $unc }パスに共有名がありません

journal.cli.depict.admission.identity.path.size = パスが{ $limit }バイトを超えています

journal.cli.depict.admission.identity.prepared = インストールのアイデンティティレコードは準備済みです

journal.cli.depict.admission.identity.record.missing = 名前空間レコードがありません

journal.cli.depict.admission.identity.record.size = アイデンティティレコードが上限を超えています

journal.cli.depict.admission.identity.root.mismatch = レコードが要求されたルートに紐付いていません

journal.cli.depict.admission.identity.storage.directory = ストレージのパスがディレクトリではありません

journal.cli.depict.admission.identity.storage.file = ストレージのパスが通常のファイルではありません

journal.cli.depict.admission.identity.storage.reparse = ストレージのパスは再解析ポイントです

journal.cli.depict.admission.identity.tombstoned = インストールのアイデンティティレコードは削除の印付き (tombstone)です

journal.cli.depict.admission.nonce = 無効な起動エンドポイントのnonce

journal.cli.depict.admission.obsolete = 古い{ $windows }起動マーカー

journal.cli.depict.admission.offer.mismatch = 起動オファーの由来が一致しません

journal.cli.depict.admission.parent.mismatch = 起動サーバーが直接の親プロセスと一致しません

journal.cli.depict.admission.parent.provenance = 無効な親プロセスの起動由来

journal.cli.depict.admission.peer.unverified = 起動パイプのピアが稼働中であることを検証できません

journal.cli.depict.admission.process.creation = 現在の{ $windows }プロセスの作成{ $filetime }は利用できません

journal.cli.depict.admission.process.signaled = 現在の{ $windows }プロセスはシグナル通知されています

journal.cli.depict.admission.provenance = 無効な起動由来

journal.cli.depict.admission.record.ascii = アイデンティティレコードが{ $ascii }ではありません

journal.cli.depict.admission.record.checksum = アイデンティティレコードのチェックサムが一致しません

journal.cli.depict.admission.record.field = 無効なアイデンティティレコードの{ $field }

journal.cli.depict.admission.record.lines = アイデンティティレコードが{ $linefeed }区切りのちょうど8行ではありません

journal.cli.depict.admission.record.size = アイデンティティレコードが{ $size }を超えています

journal.cli.depict.admission.root.missing = 起動実行ファイルにインストールルートがありません

journal.cli.depict.admission.server.mismatch = 起動パイプサーバーのアイデンティティが一致しません

journal.cli.depict.admission.snapshot.absent = 現在のプロセスが親スナップショットにありません

journal.cli.depict.admission.task.provenance = 無効なインストール済みタスクの由来

journal.cli.depict.admission.wait.complete = 起動{ $io }待機に失敗しました: { $error } ({ $io }のキャンセルは完了)

journal.cli.depict.admission.wait.deadline.complete = 起動の期限が過ぎました ({ $io }のキャンセルは完了)

journal.cli.depict.admission.wait.deadline.incomplete = 起動の期限が過ぎました ({ $io }のクリーンアップは未完了のまま保持)

journal.cli.depict.admission.wait.incomplete = 起動{ $io }待機に失敗しました: { $error } ({ $io }のクリーンアップは未完了のまま保持)

journal.cli.depict.detection.unavailable = 物体検出は利用できません。`{ $command }`を実行して{ $engine }のファイルを確認または修復してください。

journal.cli.depict.detection.unavailable.windows = 物体検出は利用できません。ジャーナルを修復するか再インストールしてください。

journal.cli.depict.help = usage: { $syntax }

journal.cli.depict.input.kind = 画像ではありません: { $path }。何も変更していません。代わりに画像ファイルを選んでください。

journal.cli.depict.metadata.invalid = ネイティブdepict: 無効な{ $variable } { $format }

journal.cli.describe.cancelled = describeはキャンセルされました

journal.cli.describe.decode.failed = 動画のデコードに失敗しました: { $path }

journal.cli.describe.deferred = describeは延期されました

journal.cli.describe.deferred.reason = describeは延期されました: { $reason }

journal.cli.describe.faces.skipped = 顔の追加処理をスキップしました: { $kind }

journal.cli.describe.file.encoding = 動画のパスには{ $encoding }のファイル名が必要です

journal.cli.describe.input.kind = 画面収録のファイルでも画像でもありません: { $path }。何も変更していません。代わりに動画または画像のファイルを選んでください。

journal.cli.describe.output.encode = 出力のエンコードに失敗しました: { $error }

journal.cli.describe.output.write = 出力の書き込みに失敗しました: { $error }

journal.cli.describe.path.config = ジャーナルのパスを読み取れませんでした: { $reason }

journal.cli.describe.path.home = ホームディレクトリを解決できませんでした: { $reason }

journal.cli.describe.pipeline.flat.bound = 紐付けられたディレクトリ名がすでに存在し、ディレクトリではありません

journal.cli.describe.pipeline.flat.create.flat.directory.child = { $path }のフラットディレクトリの子要素の作成に失敗しました: { $detail }

journal.cli.describe.pipeline.flat.normal = 名前は1つの通常の要素である必要があります

journal.cli.describe.pipeline.flat.read.flat.directory.identity = { $path }のフラットディレクトリのアイデンティティの読み取りに失敗しました: { $detail }

journal.cli.describe.pipeline.flat.relative = パスは通常の移植可能な要素からなる空でない並びである必要があります

journal.cli.describe.pipeline.flat.revalidate.flat.directory = { $path }のフラットディレクトリの再検証に失敗しました: { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = { $path }のフラットディレクトリの子孫要素の情報取得に失敗しました: { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = { $path }の開いたフラットディレクトリの子孫要素の情報取得に失敗しました: { $detail }

journal.cli.describe.pipeline.flat.utf8 = 名前が有効な{ $encoding }テキストではありません

journal.cli.describe.pipeline.frames.failed = describeのフレームリクエストがすべて失敗しました

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }: 移動後のインストール先を確認できませんでした: { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }: 移動失敗後のインストールを照合できませんでした: { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }: 移動後のインストールパスを再検証できませんでした: { $detail }

journal.cli.describe.pipeline.jobs = { $flag }は正の数である必要があります

journal.cli.describe.pipeline.merge.frame = 統合フレームがありません

journal.cli.describe.pipeline.metadata.object = { $segment_meta }はオブジェクトである必要があります

journal.cli.describe.pipeline.ocr.coverage = 画面の{ $ocr }のカバー範囲が不完全です。非公開のフレーム診断に抜けが残ります

journal.cli.describe.pipeline.ocr.publication = 画面の{ $ocr }の反映に失敗しました: { $kind }

journal.cli.describe.pipeline.ocr.retire = 画面の{ $ocr }の古い集計データを整理できませんでした: { $kind }

journal.cli.describe.pipeline.parent = 動画に親ディレクトリがありません

journal.cli.describe.pipeline.progress = describeのフレーム範囲で処理が進みませんでした

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = アンカーが{ $manager }ボリュームの{ $guid }パスではありません

journal.cli.describe.pipeline.publish.changed = 準備済みの反映内容が変更されました

journal.cli.describe.pipeline.publish.component = 反映先の末端が通常の要素ではありません

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = 現在のディレクトリが有効な{ $encoding }ではありません

journal.cli.describe.pipeline.publish.destination = 反映先が通常のファイルではありません

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = 公開先がすでに元ファイルと同じファイルを指しています

journal.cli.describe.pipeline.publish.destination.changed.during.publication = 反映中に反映先が変更されました

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = 公開先に通常の名前がありません

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = 公開先は再解析ポイントです

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = 公開先が通常のファイルではありません

journal.cli.describe.pipeline.publish.identity = 準備済みの反映内容のアイデンティティが変更されました

journal.cli.describe.pipeline.publish.identity.value.out.of.range = アイデンティティの値が範囲外です

journal.cli.describe.pipeline.publish.install.publication.exhausted = インストールの反映の試行回数が上限に達しました

journal.cli.describe.pipeline.publish.leaf = 反映先の末端がありません

journal.cli.describe.pipeline.publish.mode.exceeds.o = モードが{ $octal }を超えています

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = 移動の表記に途中の{ $nul }が含まれています

journal.cli.describe.pipeline.publish.parent = 反映先の親ディレクトリがありません

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = 反映先のパスが有効な{ $encoding }ではありません

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = 反映済みのファイルのアイデンティティが元のファイルと一致しません

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = 反映済みの反映先が通常のファイルではありません

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = 反映済みの反映先の名前がありません

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = 公開元と公開先が異なるボリュームにあります

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = 公開元と公開先が同じファイルを指しています

journal.cli.describe.pipeline.publish.source.has.no.normal.name = 公開元に通常の名前がありません

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = 反映前に反映元のアイデンティティが変更されました

journal.cli.describe.pipeline.publish.source.identity.is.negative = 公開元のアイデンティティが負の値です

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = 反映前に反映元の名前が変更されました

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = 反映前に反映元の名前がありません

journal.cli.describe.pipeline.publish.sync = describeの反映先の親ディレクトリの同期に失敗しました: { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = describeフレーム{ $frame }が同じタイムスタンプで再び現れませんでした

journal.cli.describe.pipeline.record.parent.changed = 画面テキストの親ディレクトリが変更されました

journal.cli.describe.pipeline.record.parent.plain = 画面テキストの親ディレクトリが通常のディレクトリではありません

journal.cli.describe.pipeline.reopen = describeはフレームの中身を取り出すために動画を開き直せませんでした

journal.cli.describe.pipeline.resize = 分類フレームのサイズ変更に失敗しました

journal.cli.describe.pipeline.response.id = セッション応答にIDがありません

journal.cli.describe.pipeline.response.unmatched = 対応するリクエストのない応答

journal.cli.describe.pipeline.retry.binding = { $ocr }再試行フレームの紐付けが変更されました

journal.cli.describe.pipeline.retry.evidence.missing = 再試行の証拠がありません

journal.cli.describe.pipeline.retry.handler = ネイティブの失敗ハンドラーが変更されました

journal.cli.describe.pipeline.retry.id = ネイティブの再試行アイデンティティが{ $encoding }ではありません

journal.cli.describe.pipeline.retry.incomplete = { $ocr }再試行が最後の対象フレームに到達しませんでした

journal.cli.describe.pipeline.retry.input.changed = 読み取り中に再試行の入力が変更されました

journal.cli.describe.pipeline.retry.input.regular = 再試行の入力が通常のファイルではありません

journal.cli.describe.pipeline.retry.io.allocate = 準備用ファイルを割り当てられませんでした

journal.cli.describe.pipeline.retry.io.dest.namespace = 反映前に反映先の名前空間が変更されました

journal.cli.describe.pipeline.retry.io.file.kind = 項目が通常のファイルではありません

journal.cli.describe.pipeline.retry.io.file.reparse = 項目は再解析ポイントです

journal.cli.describe.pipeline.retry.io.fsync = { $path }の親ディレクトリのfsyncに一部問題があります: { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = 反映前に、紐付けられた親ディレクトリのアイデンティティが変更されました

journal.cli.describe.pipeline.retry.io.parent.kind = 親が実体のあるディレクトリではありません

journal.cli.describe.pipeline.retry.io.parent.rename = 反映前に親パス名が変更されました

journal.cli.describe.pipeline.retry.io.parent.reparse = 親ディレクトリが再解析ポイントです

journal.cli.describe.pipeline.retry.io.prepare = 準備中に準備用ファイルのアイデンティティが変更されました

journal.cli.describe.pipeline.retry.io.stage.identity = 反映前に準備用ファイルのアイデンティティが変更されました

journal.cli.describe.pipeline.retry.io.stage.namespace = 反映前に準備用ファイルの名前空間が変更されました

journal.cli.describe.pipeline.retry.io.tmp = 一意な一時ファイルを割り当てられませんでした

journal.cli.describe.pipeline.retry.journal = ネイティブの再試行ジャーナルが一致しません

journal.cli.describe.pipeline.retry.open = { $ocr }再試行のために動画を開き直せませんでした

journal.cli.describe.pipeline.retry.permission.changed = ネイティブの再試行の権限が変更されました

journal.cli.describe.pipeline.retry.permission.missing = ネイティブの再試行の権限がありません

journal.cli.describe.pipeline.root.canonicalize.journal.root = ジャーナルのルートを正規化できませんでした: { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = { $cloud_files }同期ルートの状態を検証できませんでした

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = ファイルシステムが{ $ntfs }または{ $refs }ではありません

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = ファイルシステムの種類を検証できませんでした

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = ジャーナルのルートに再解析ポイントが含まれています

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = ジャーナルのルートに途中の{ $nul }が含まれています

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = ジャーナルのルートに、移植可能な名前として無効なものがあります

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = ジャーナルのルートは{ $cloud_files }同期ルートです

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = ジャーナルのルートは再解析ポイントです

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = ジャーナルのルートは非ローカルボリューム上にあります

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = ジャーナルのルートは{ $ram }ディスク上にあります

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = ジャーナルのルートはリムーバブルメディアまたは光学メディア上にあります

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = ジャーナルのルートは字句的に正規化されている必要があります

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = ジャーナルのルートには完全修飾のドライブパスを使う必要があります

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = ジャーナルのルートのボリューム種類が不明です

journal.cli.describe.pipeline.root.open.filesystem.root = ファイルシステムのルートを開けませんでした: { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = ジャーナルのディレクトリを開けませんでした: { $detail }

journal.cli.describe.pipeline.root.open.journal.root = ジャーナルのルートを開けませんでした: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = ジャーナルのルートの親ディレクトリを開けませんでした: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = ジャーナルのルートの名前空間ウォッチを開けませんでした: { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = 検証済みのドライブルートを開けませんでした: { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = 検証済みのジャーナルのルートを開けませんでした: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = ジャーナルのルートの親ディレクトリの属性を問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = ジャーナルのルートの属性を問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = ジャーナルのルートのドライブ種類を問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = ジャーナルのルートのアイデンティティを問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = ジャーナルのルートの名前空間ウォッチの属性を問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = ジャーナルのルートの名前空間ウォッチのアイデンティティを問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = 保持中のジャーナルのルートの属性を問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = 保持中のジャーナルのルートのアイデンティティを問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = 検証済みのドライブルートの属性を問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = 検証済みのドライブルートのアイデンティティを問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = 検証済みのジャーナルのルートの属性を問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = 検証済みのジャーナルのルートのアイデンティティを問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = 元ファイルのアイデンティティを読み取れませんでした: { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = 取得したジャーナルのルートの情報を再取得できませんでした: { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = 取得したジャーナルのルートの情報を取得できませんでした: { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = 正規ルートの要素の情報を取得できませんでした: { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = 開いた正規ルートの要素の情報を取得できませんでした: { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = 開いたファイルシステムのルートの情報を取得できませんでした: { $detail }

journal.cli.describe.pipeline.row.frame = describeの行に{ $frame_key }がありません

journal.cli.describe.pipeline.source.bytes = { $ocr }の元データのバイト列が変更されました

journal.cli.describe.pipeline.source.changed = 反映前に{ $ocr }の元データが変更されました

journal.cli.describe.pipeline.source.identity = { $ocr }の元データのアイデンティティが変更されました

journal.cli.describe.pipeline.source.open = 開く途中で{ $ocr }の元データが変更されました

journal.cli.describe.pipeline.source.plain = { $ocr }の元データが通常のファイルではありません

journal.cli.describe.pipeline.temp = describe用の一時ファイルを割り当てられませんでした

journal.cli.describe.pipeline.timestamp = describeフレーム{ $frame }にタイムスタンプがありません

journal.cli.describe.pipeline.windows.cleanup = { $detail } (準備用ファイル{ $stage }を削除できませんでした: { $error })

journal.cli.describe.pipeline.windows.name.alternate.data.stream = 名前にコロンが含まれています

journal.cli.describe.pipeline.windows.name.control = 名前に制御文字が含まれています

journal.cli.describe.pipeline.windows.name.dot.component = 「.」および「..」は有効な名前ではありません

journal.cli.describe.pipeline.windows.name.empty = 名前が空です

journal.cli.describe.pipeline.windows.name.forbidden.character = 名前に{ $windows }で許可されない文字が含まれています

journal.cli.describe.pipeline.windows.name.reserved.device = この名前は{ $windows }で予約されています

journal.cli.describe.pipeline.windows.name.root.or.prefix = 名前は1つの相対要素である必要があります

journal.cli.describe.pipeline.windows.name.separator = 名前にパス区切り文字が含まれています

journal.cli.describe.pipeline.windows.name.too.long = 名前が{ $length_limit } { $encoding }バイトを超えています

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = 名前がドットまたはスペースで終わっています

journal.cli.describe.pipeline.windows.path.already.exists = 新規作成のみの実行中に反映先のパスの上位要素「{ $component }」が出現しました

journal.cli.describe.pipeline.windows.path.classify.install.source = インストール元を分類できませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.component = 反映先のパスの要素は移植可能ではありません: { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = 反映先のパスの上位要素を作成できませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = 反映先のパスに「.」または「..」が含まれています

journal.cli.describe.pipeline.windows.path.drive.relative = 反映先のパスがドライブ相対パスです

journal.cli.describe.pipeline.windows.path.empty = 反映先のパスが空です

journal.cli.describe.pipeline.windows.path.identity.changed = 保持された階層{ $level }で反映先のパスのアイデンティティが変更されました

journal.cli.describe.pipeline.windows.path.identity.mismatch = 作成から開き直すまでの間に、反映先のパスの上位要素「{ $component }」のアイデンティティが変更されました

journal.cli.describe.pipeline.windows.path.interior.nul = 反映先のパスに途中の{ $nul }が含まれています

journal.cli.describe.pipeline.windows.path.missing = 反映先のパスの要素「{ $component }」が存在しません

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = 反映先のパスの移動先の表記が末端の親ディレクトリを指さなくなりました

journal.cli.describe.pipeline.windows.path.not.directory = 反映先のパスの上位要素「{ $component }」がディレクトリではありません

journal.cli.describe.pipeline.windows.path.not.regular.file = 反映先のパスの末端「{ $component }」が通常のファイルではありません

journal.cli.describe.pipeline.windows.path.open.install.source = インストール元を開けませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = 反映先のパスの上位要素を開けませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = 反映先のパスのアンカーを開けませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = 反映先のパスの移動先の表記を開けませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = 反映先のパスが拡張長の上限を超えています

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = インストールパスの属性を問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = インストール元のアイデンティティを問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = 反映先のパスの属性を問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = 反映先のパスのアイデンティティを問い合わせられませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = 反映先のパスの上位要素を開き直せませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = 反映先のパスの上位要素「{ $component }」は再解析ポイントです

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = 反映先のパスの現在のディレクトリを解決できませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = 分類後にインストール元を再検証できませんでした: { $detail }

journal.cli.describe.pipeline.windows.path.root.only = 反映先のパスがドライブルートのみで、反映先がありません

journal.cli.describe.pipeline.windows.path.rooted.without.drive = 反映先のパスがドライブ指定のないルートパスです

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = 反映先のパスに{ $unc }またはデバイスプレフィックスが含まれています

journal.cli.describe.pipeline.windows.path.unstable = 反映先のパスに{ $manager }ボリュームの{ $guid }がありません: { $detail }

journal.cli.describe.pipeline.withdraw = 画面の{ $ocr }の取り下げを準備できませんでした: { $detail }

journal.cli.describe.settings.finite = { $setting }は有限の数値である必要があります

journal.cli.describe.settings.importance = { $setting }は{ $ignore }、{ $low }、{ $normal }、{ $high }のいずれかである必要があります

journal.cli.describe.settings.object = { $setting }はオブジェクトである必要があります

journal.cli.describe.settings.string = { $setting }は文字列である必要があります

journal.cli.describe.settings.strings = { $setting }は文字列の配列である必要があります

journal.cli.describe.settings.uint = { $setting }は符号なし32ビット整数である必要があります

journal.cli.describe.stored.error.empty = { $category }のMarkdown応答が空です

journal.cli.describe.stored.error.incomplete = 抽出が完了しませんでした

journal.cli.describe.stored.error.invalid = 無効な{ $format }応答

journal.cli.describe.stored.error.invalid.category = { $category }の無効な{ $format }応答: { $error }

journal.cli.describe.stored.error.resize = 抽出フレームのサイズ変更に失敗しました

journal.cli.describe.stored.error.schema = { $category }のスキーマ検証に失敗しました

journal.cli.describe.stored.error.schema.detail = { $category }のスキーマ検証に失敗しました: { $errors }

journal.cli.describe.stored.error.truncated = { $category }のMarkdown応答が途中で切れています

journal.cli.describe.stored.note.bounded = [{ $mark }: ジャーナルに入れる前に抽出出力を制限しました (異常な長さを整形または切り詰め済み)]

journal.cli.describe.stored.note.ocr = 画面から認識したテキストです。認識誤りが含まれることがあります。これは画面に見えていた内容を示すもので、読んだもの、入力したもの、行ったことを示すものではありません。パスワードなどの機密情報の伏せ字化はできる範囲で行います。画面の説明から除外した内容は、このテキストからは削除されません。

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: エラー: 不明な引数: { $argument }

journal.cli.describe.usage.backfill.arguments = usage: { $syntax }{ $line_break }{ $command }: エラー: 未処理の顔の処理には{ $arguments }が必要です

journal.cli.describe.usage.backfill.budget = usage: { $syntax }{ $line_break }{ $command }: エラー: 未処理の顔の処理の上限が許容範囲外です

journal.cli.describe.usage.backfill.desktop = usage: { $syntax }{ $line_break }{ $command }: エラー: 未処理の顔の処理はデスクトップのジャーナルでのみ利用できます

journal.cli.describe.usage.describe.repeated = usage: { $syntax }{ $line_break }{ $command }: エラー: { $describe_flag }が複数回指定されました

journal.cli.describe.usage.file.extra = usage: { $syntax }{ $line_break }{ $command }: エラー: 動画パスは1つだけ指定できます

journal.cli.describe.usage.file.required = usage: { $syntax }{ $line_break }{ $command }: エラー: 次の引数が必要です: { $file }

journal.cli.describe.usage.frames.repeated = usage: { $syntax }{ $line_break }{ $command }: エラー: { $frames_only_flag }が複数回指定されました

journal.cli.describe.usage.help = usage: { $syntax }

journal.cli.describe.usage.help.extra = usage: { $syntax }{ $line_break }{ $command }: エラー: { $help_flag }にはほかの引数を指定できません

journal.cli.describe.usage.jobs.positive = usage: { $syntax }{ $line_break }{ $command }: エラー: { $jobs_flag }には正の整数が必要です

journal.cli.describe.usage.jobs.repeated = usage: { $syntax }{ $line_break }{ $command }: エラー: { $jobs_flag }が複数回指定されました

journal.cli.describe.usage.journal.path = usage: { $syntax }{ $line_break }{ $command }: エラー: { $journal_flag }にはパスが必要です

journal.cli.describe.usage.journal.repeated = usage: { $syntax }{ $line_break }{ $command }: エラー: { $journal_flag }が複数回指定されました

journal.cli.describe.usage.mode.required = usage: { $syntax }{ $line_break }{ $command }: エラー: { $frames_only_flag }または{ $describe_flag }のどちらか一方が必要です

journal.cli.describe.usage.redo.mode = usage: { $syntax }{ $line_break }{ $command }: エラー: { $redo_flag }には{ $describe_flag }が必要です

journal.cli.describe.usage.redo.repeated = usage: { $syntax }{ $line_break }{ $command }: エラー: { $redo_flag }が複数回指定されました

journal.cli.describe.usage.registry.extra = usage: { $syntax }{ $line_break }{ $command }: エラー: { $category_registry_flag }にはほかの引数を指定できません

journal.cli.describe.usage.version.extra = usage: { $syntax }{ $line_break }{ $command }: エラー: { $version_flag }にはほかの引数を指定できません

journal.cli.host.arguments.invalid = { $command }: エラー: 無効な引数です

journal.cli.host.backfill.facet.ids.help = usage: { $syntax }{ $line_break }{ $line_break }すべての分野の宣言で不足している{ $term }識別子を一括で補います。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }補った分野IDをディスクに書き込む (デフォルトは予行){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: エラー: { $error }

journal.cli.host.backfill.facet.ids.usage = usage: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
   *[other] { $backfilled_quantity ->
       *[other] 分野を{ $scanned }個調べ、{ $backfilled }個の分野にIDを補いました。
    }
}

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
   *[other] { $backfilled_quantity ->
       *[other] 予行: 分野を{ $scanned }個調べました。{ $backfilled }個の分野でIDが必要です (適用するには{ $literal_commit }を指定)。
    }
}

journal.cli.host.check.help = usage: { $syntax }{ $line_break }{ $line_break }同梱のローカルジャーナルモデルの準備状況の判定結果です。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }エージェント向けに準備状況の判定結果を{ $term }で出力する{ $line_break }

journal.cli.host.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: アイデンティティの受け入れ判定で拒否されました: { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: ホームディレクトリを使用できませんでした: { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: アイデンティティのルートが拒否されました: { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: ジャーナルのパスが拒否されました: { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = { $path }の設定ファイルを読み取れませんでした。設定は変更されていません。ファイルを修復するかバックアップから{ $literal_1 }を復元してから、もう一度お試しください。

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: 拒否されました: ファイルシステムをまたいで移動できません (ファイルシステムID { $source_device }と{ $target_device })。「{ $literal_1 }」でジャーナルを停止し、ジャーナルのフォルダを新しいパスへコピーし、{ $literal_3 }を使ってから、「{ $literal_2 }」で再起動してください

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: 拒否されました: { $literal_3 }には非アクティブな対象が必要です。現在は{ $current_state }、対象は{ $target_state }です。有効なフラグ: { $literal_1 }、{ $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: ジャーナルはすでに{ $path }に設定されています

journal.cli.host.config.execute.before.mutation = solstone journal config: 変更前に拒否されました: { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: 警告: { $literal_1 }は確認と対象の稼働チェックをスキップします

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: 拒否されました: 移動先がすでに存在します: { $path }

journal.cli.host.config.help = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }構成済みのジャーナルのパスとソースを表示する{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }このインストールで使うジャーナルのパスを変更する{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: 拒否されました: ジャーナルのパスにシェルが解釈する文字が含まれています: { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: 拒否されました: { $path }はソースツリーのフォールバックパスですが、これはソースのチェックアウトではありません

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = 元のジャーナルのフォルダでサービスを再起動できませんでした

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: 拒否されました: 移動元が存在しません: { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: 拒否されました: 移動先の親ディレクトリが存在しません: { $directory }

journal.cli.host.config.overlap = solstone journal config: 拒否されました: { $target }が現在のジャーナルのフォルダ{ $current }と重なっています

journal.cli.host.config.plan.action.action = 操作: { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = 現在のジャーナルはそのまま残ります。あとでもう一度引き継ぐには: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = 現在: { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = 予行: はい (実際には変更しません)

journal.cli.host.config.plan.filesystem.different.devices = ファイルシステム: 異なるデバイス

journal.cli.host.config.plan.filesystem.same.device = ファイルシステム: 同じデバイス

journal.cli.host.config.plan.move = 移動

journal.cli.host.config.plan.plan.summary = { $literal_1 } - 計画の概要

journal.cli.host.config.plan.proceed = 続行

journal.cli.host.config.plan.re.run.with.yes.proceed = 続行するには{ $literal_1 }を付けて再実行してください

journal.cli.host.config.plan.switch = 切り替え

journal.cli.host.config.plan.target.path.state = 対象: { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = 保存済みのジャーナルの場所が認識できないか読み取れませんでした。設定は変更されていません

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = 設定を読み取れませんでした。設定は変更されていません: { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = ジャーナルのフォルダの移動には、管理された{ $literal_1 }インストールが必要です

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: 拒否されました: { $path }を読み取れません: { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = このコマンドの待機中にジャーナルの場所が変更されました。フォルダの変更をもう一度お試しください

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: 拒否されました: 現在は{ $current_state }、対象は{ $target_state }です。有効なフラグ: { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = ジャーナルのパスが{ $literal_1 }ではありません

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: 移動前にサービスを停止できませんでした ({ $error })

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: 移動前にサービスを停止できませんでした

journal.cli.host.config.run.move.move.failed.e = solstone journal config: 移動に失敗しました: { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = ジャーナルを移動しました。ラッパーを更新しました。サービスを再起動しました。

journal.cli.host.config.run.move.remains.at.target.could.not = ジャーナルは{ $target }に残っています。新しい場所を保存しきれませんでした: { $e }。再試行: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = ジャーナルは{ $target }に残っています。再試行: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = サービスはインストール済みですが実行中ではありません。ジャーナルを移動しました。ラッパーを更新しました。

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = サービスは未インストールです。ジャーナルを移動しました。ラッパーを更新しました。

journal.cli.host.config.run.move.wrapper.updated.target.but.service = ラッパーを{ $target }に更新しましたが、サービスの起動に失敗しました。手動で再起動してください

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: 拒否されました: { $path }を作成できません: { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: 拒否されました: 管理対象のラッパーを調べられません: { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: 拒否されました: 管理対象のラッパーをロックできません: { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = 新しいジャーナルの場所を保存しきれませんでした: { $message }。再試行: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = 新しいジャーナルの場所を保存しきれませんでした: { $e }。再試行: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = ジャーナルのフォルダを変更する前にサービスを停止できませんでした

journal.cli.host.config.run.switch.now.at.target.could.not = ジャーナルは現在{ $target }にあります。サービスを更新できませんでした: { $error }。再試行: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = サービスはインストール済みですが実行中ではありません。ラッパーを更新しました。

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = サービスは未インストールです。ラッパーを更新しました。

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: ラッパーを{ $target }に書き換えましたが、ジャーナルサービスの再起動を実行できませんでした ({ $error })。手動で再起動してください

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: ラッパーを{ $target }に書き換えましたが、「{ $literal_1 }」が終了コード{ $code }で終了しました。調べて手動で再起動してください

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = ラッパーを更新しました。サービスを再起動しました。

journal.cli.host.config.run.unsupported.folder.service.action = 対応していないジャーナルフォルダのサービス操作です

journal.cli.host.config.service.summary.service.installed.and.running.will = サービス: インストール済みかつ実行中。停止、移動、ラッパーの書き換え、再起動を行います

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = サービス: インストール済みかつ実行中。ラッパーの書き換え、再起動を行います

journal.cli.host.config.service.summary.service.installed.but.not.running = サービス: インストール済みですが実行中ではありません。移動し、ラッパーを書き換えます

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = サービス: インストール済みですが実行中ではありません。ラッパーを書き換えます

journal.cli.host.config.service.summary.service.not.installed.will.move = サービス: 未インストール。移動し、ラッパーを書き換えます

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = サービス: 未インストール。ラッパーを書き換えます

journal.cli.host.config.show.next.next = 次: { $next }

journal.cli.host.config.show.source.built.in.default = 組み込みのデフォルト ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = ソースツリーのフォールバック

journal.cli.host.config.show.source.user.toml = ユーザー単位の設定 ({ $literal_1 })

journal.cli.host.config.state.active = アクティブ

journal.cli.host.config.state.not.active = 非アクティブ

journal.cli.host.config.usage = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = { $path }を別の場所へ移してから、「{ $literal_1 }」を実行してください

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: 拒否されました: { $wrapper }は管理対象のラッパーではありません (先に「{ $literal_1 }」を実行してラッパーをインストールしてください)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = コントラクト: ブラウザスキーマのバイト列が{ $literal_1 }と異なります

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = コントラクト: ブラウザスキーマ{ $path }を読み取れません: { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = コントラクト: 無効な{ $literal_1 }スキーマ{ $path }: { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = コントラクト: 必要なスキーマソースがありません: { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = コントラクト: { $path }: ジャーナルコントラクト形式ID 「{ $format_id }」が重複しています

journal.cli.host.contract.build.bundle.path.format.id.must.be = コントラクト: { $path }: { $literal_1 }は文字列である必要があります

journal.cli.host.contract.build.bundle.schema.must.be.json.object = コントラクト: スキーマは{ $literal_1 }オブジェクトである必要があります: { $path }

journal.cli.host.contract.build.help = usage: { $syntax }{ $line_break }{ $line_break }ジャーナルのコントラクトバンドルをビルドします。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }書き込まずにバンドルが最新かどうか確認する{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }コントラクトのチェックアウトまたはインストール済みパッケージのルート{ $line_break }

journal.cli.host.contract.build.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = usage: { $syntax }{ $line_break }{ $line_break }バンドルとジャーナルファイルをスキーマと照合します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }検証する追加のジャーナルルート (複数指定可){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }コントラクトのチェックアウトまたはインストール済みパッケージのルート{ $line_break }

journal.cli.host.contract.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = solstone journal contractのバンドルの形式が正しくありません

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }: 削除された形式

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }: 削除されたキーフィールド「{ $field }」

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }: 削除された生成元パス「{ $path }」

journal.cli.host.contract.discover.schema.sources.path.missing.meta = コントラクト: { $path }: { $contract_meta }がありません

journal.cli.host.contract.fixture.journal.fixture.missing.path = コントラクト: フィクスチャジャーナルがありません: { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = 無効な{ $literal_1 }スキーマ: { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = コントラクト: solstoneのパッケージツリーが見つかりません: { $path }

journal.cli.host.contract.help = usage: { $syntax }{ $line_break }{ $line_break }ジャーナルのコントラクトバンドルをビルドおよび検証します。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }コントラクトバンドルをビルドする{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }バンドルとジャーナルファイルを確認する{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = コントラクト: { $path }内の無効な{ $literal_1 }: { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = コントラクト: { $path }: { $literal_1 }はリストである必要があります

journal.cli.host.contract.metadata.path.key.fields.must.be = コントラクト: { $path }: { $literal_1 }はリストである必要があります

journal.cli.host.contract.metadata.path.missing.metadata.key = コントラクト: { $path }: コントラクトのメタデータがありません: { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = コントラクト: 現在の実行ファイルを調べられませんでした: { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = コントラクト: { $path }からインストール済みのsolstoneパッケージまたはソースのチェックアウトを見つけられませんでした

journal.cli.host.contract.run.build.cannot.create.bundle.directory = コントラクト: バンドルディレクトリを作成できません: { $error }

journal.cli.host.contract.run.build.cannot.write.path = コントラクト: { $path }に書き込めません: { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path }は古くなっています。`{ $literal_1 }`を実行してください

journal.cli.host.contract.run.build.wrote.path = { $path }を書き込みました

journal.cli.host.contract.run.check.bundle.artifact.missing.path = コントラクト: バンドルの成果物がありません: { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = コントラクト: { $path }以下にコントラクト対象ファイルが見つかりませんでした

journal.cli.host.contract.run.check.tree.not.found.path.expected = コントラクト: ジャーナルのツリーが見つかりません: { $path } (想定: { $expected })

journal.cli.host.contract.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = 対応していないコントラクトファイルの種類です: { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 }にはヘッダー行が必要です

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = 無効な{ $literal_1 }: { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = 行は{ $literal_1 }オブジェクトである必要があります

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = スキーマ定義がありません

journal.cli.host.contract.validate.json.invalid.json = 無効な{ $literal_1 }: { $error }

journal.cli.host.contract.validated = { $quantity ->
   *[other] { $root }以下のコントラクト対象ファイルを{ $display_count }個検証しました
}

journal.cli.host.contract.walk.four.levels.cannot.read.entry = コントラクト: ジャーナルの項目を読み取れません: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = コントラクト: { $path }を読み取れません: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = コントラクト: スキーマ項目を読み取れません: { $error }

journal.cli.host.convey.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term }ウェブインターフェイス{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }待ち受けるポート{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }デバッグログをオンにする{ $line_break }

journal.cli.host.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.cortex.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } { $term_4 }処理モジュールマネージャー{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }デバッグログをオンにする{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = cortexサービスの実行に失敗しました: { $error }

journal.cli.host.cortex.usage = usage: { $syntax }{ $line_break }

journal.cli.host.down.help = usage: { $syntax }{ $line_break }{ $line_break }ジャーナルサービスを停止します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.facet.candidates.help = usage: { $syntax }{ $line_break }{ $line_break }繰り返し出てくる分野の候補をリストに追加します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }デバッグログをオンにする{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
   *[other] 分野の候補を{ $display_count }件追加または更新しました。
}

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: エラー: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: エラー: ジャーナルのルート{ $path }がディレクトリではありません

journal.cli.host.facet.candidates.usage = usage: { $syntax }{ $line_break }

journal.cli.host.grab.help = usage: { $syntax }{ $line_break }{ $line_break }検出済みの画面の画像を確認し、任意で画像ファイルとして書き出します。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }パストークン: { $path_tokens }{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }選択した画面の画像をここに書き出す ({ $extension }、{ $extension_12 }、{ $extension_13 }、または{ $line_break }{ $spaces_17 }{ $extension_15 }){ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }既存の出力パスを置き換える{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }表や通常の出力の代わりに{ $term }を出力する{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }デバッグログをオンにする{ $line_break }

journal.cli.host.grab.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
   *[other] Callosum: クライアント{ $clients }件
}

journal.cli.host.health.ced.ready = ced.cpp音声タグエンジンとモデルの準備ができました

journal.cli.host.health.ced.unsupported = cedのインストール: 対応していないプラットフォーム{ $os }/{ $arch }のため、ced音声タグのファイルをスキップします

journal.cli.host.health.crash.attempts = { $quantity ->
   *[other] { $space_2 }{ $name } 再起動の試行{ $attempts }回
}

journal.cli.host.health.crash.reason = { $quantity ->
   *[other] { $space_2 }{ $name } 再起動の試行{ $attempts }回{ $space_2 }{ $reason }
}

journal.cli.host.health.crashed = { $line_break }予期せず終了しました:{ $line_break }

journal.cli.host.health.heartbeat.ok = 定期シグナル: 正常{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }定期シグナル: 古くなっています ({ $stale })

journal.cli.host.health.held = { $space_2 }保留中 { $partition } { $reason }

journal.cli.host.health.help = usage: { $syntax }{ $line_break }{ $line_break }スーパーバイザーの保持済みサービス状態を表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }デバッグ出力をオンにする{ $line_break }

journal.cli.host.health.logs.help = usage: { $syntax }{ $line_break }{ $line_break }サービスの動作ログを表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }表示する行数 (デフォルト: 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }ログ出力に追従する{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }{ $argument }以降の行を表示する{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }1つのサービスの行を表示する{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $argument_16 }に一致する行を表示する{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }デバッグ出力をオンにする{ $line_break }

journal.cli.host.health.logs.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = メディア処理: 報告なし

journal.cli.host.health.media.depth.stale = メディア処理: { $depth }件未完了 (古くなっています。最後のbeaconから{ $seconds }秒)

journal.cli.host.health.media.idle = メディア処理: 待機中

journal.cli.host.health.media.pending = メディア処理: { $depth }件未完了

journal.cli.host.health.media.stale = メディア処理: 古くなっています (最後のbeaconから{ $seconds }秒)

journal.cli.host.health.not.running = 接続できません: ジャーナルは実行中ではありません{ $line_break }

journal.cli.host.health.queue = { $space_2 }順番待ち { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }順番待ちの保留 { $reason } { $details }

journal.cli.host.health.rfdetr.assets = RF-DETRのファイルが利用できないため、物体検出の一部に問題があります。画面の説明は引き続き行われます。RF-DETRのファイルを確認または修復するには、`{ $command }`を使ってください。

journal.cli.host.health.rfdetr.package = 物体検出は利用できません。ジャーナルを修復するか再インストールしてください。

journal.cli.host.health.rfdetr.ready = rf-detr.cpp物体検出エンジンとモデルの準備ができました

journal.cli.host.health.rfdetr.unsupported = rf-detrのインストール: 対応していないプラットフォーム{ $os }/{ $arch }のため、rf-detr物体検出のファイルをスキップします

journal.cli.host.health.runtime = 接続できません: 状態確認のランタイムが利用できません: { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }稼働時間: { $days }日

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }稼働時間: { $days }日{ $hours }時間

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }稼働時間: { $days }日{ $hours }時間{ $minutes }分

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }稼働時間: { $days }日{ $minutes }分

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }稼働時間: { $hours }時間

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }稼働時間: { $hours }時間{ $minutes }分

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }稼働時間: { $minutes }分

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }稼働時間: { $seconds }秒

journal.cli.host.health.services = サービス:{ $line_break }

journal.cli.host.health.socket.encoding = 接続できません: callosumのソケットパスが有効なUTF-8ではありません{ $line_break }

journal.cli.host.health.socket.inspect = 接続できません: callosumのソケットを調べられません: { $reason }{ $line_break }

journal.cli.host.health.socket.missing = 接続できません: { $path }にcallosumのソケットが見つかりません{ $line_break }

journal.cli.host.health.socket.type = パスがUnixソケットではありません

journal.cli.host.health.status.error = 接続できません: スーパーバイザーのステータスエラー: { $service }: { $reason }{ $line_break }

journal.cli.host.health.status.invalid = 接続できません: スーパーバイザーが{ $path }で無効なステータスのペイロードを送信しました

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration }秒

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration }秒{ $space_2 }低速 (上限{ $limit }秒)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration }秒{ $space_2 }止まっています (上限{ $limit }秒)

journal.cli.host.health.tasks = タスク:{ $line_break }

journal.cli.host.health.tasks.empty = タスク: なし{ $line_break }

journal.cli.host.health.timeout = スーパーバイザーのステータスを待っている間にタイムアウトしました (10秒){ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
   *[other] スーパーバイザーのステータスを待っている間にタイムアウトしました (10秒、形式が正しくないフレーム{ $count }件を破棄){ $line_break }
}

journal.cli.host.health.usage = usage: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = usage: { $syntax }{ $line_break }{ $line_break }決定論的なシステム状態の修復を実行します{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }前回の実行からの時間に関わらず完全チェックを実行する{ $line_break }

journal.cli.host.heartbeat.oplog = 定期シグナルの動作ログを作成できませんでした: { $detail }

journal.cli.host.heartbeat.usage = usage: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = ホスト型{ $service }サービスの受け入れ判定で拒否されました: { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = インポート日の通知を表示できませんでした: { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = インポートサイズを表示できませんでした: { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = parakeetのファイル: { $literal_2 }から{ $model } { $literal_4 }モデル ({ $literal_3 })をダウンロードしています。{ $literal_1 }を参照してください。

journal.cli.host.install.models.help.v2 = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }{ $term }に同梱の{ $argument }モデル (ローカル{ $argument_8 }および同梱の{ $line_break }{ $term_9 }{ $path }のファイル)をインストールおよび検証します。デフォルトの動作ではローカルの{ $argument_8 }成果物を確認し、{ $line_break }不足していれば取得します。{ $flag }は再取得し、{ $flag_12 }は検証のみを行い、{ $line_break }問題があれば0以外で終了します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }取得せずに同梱のファイルとローカルの{ $argument_8 }成果物を{ $line_break }{ $spaces_24 }検証する{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }準備状況を無視し、ローカルの{ $argument_8 }成果物を再取得して{ $line_break }{ $spaces_24 }検証する{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }ジャーナルの準備に必要な同梱モデルのみをインストールまたは{ $line_break }{ $spaces_24 }検証し、任意のプロバイダーは取得しない{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }インストールまたは検証するジャーナルのバリアント。{ $literal }は{ $line_break }{ $spaces_24 }{ $literal_27 }{ $path_28 }上の{ $argument_26 }を参照し、そのあと{ $literal }で検出する{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = { $literal_1 }のインストール: 対応していないプラットフォーム{ $os }/{ $arch }のため、{ $literal_1 }物体検出のファイルをスキップします

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = parakeetモデル{ $model_name }: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = parakeetモデル{ $model_name }: ダウンロードを検証しています

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = parakeetセットアップ: ダウンロードを開始しています

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = parakeetセットアップ: 必要なファイルをダウンロードしています: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = parakeetの音声認識モデルを準備しています: { $model_name }

journal.cli.host.install.models.parakeet.not.used = このジャーナルはこのコンピューターでParakeetを使わないため、ダウンロードしませんでした。それでもダウンロードするには{ $force }を付けてください。

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = { $literal_1 }チェックに失敗しました: { $path }にモデルがありません

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = { $literal_1 }チェックに失敗しました: { $path }に{ $name }がありません

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = { $literal_1 }チェックに失敗しました: { $path }の{ $name }は実行できません

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.record = { $literal_1 }チェックに失敗しました: 音声認識モデルのインストール記録がないか、読み取れないか、{ $path }のファイルと一致しません。修復するには`{ $install_command }`を実行してください。

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = parakeetのモデルパスがありません

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = parakeetのパスがありません

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = parakeetのインストール: 対応していないプラットフォーム{ $os }/{ $arch }。対応: { $literal_1 }、{ $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet: windowsでは音声認識がjournalアプリに含まれているため、ダウンロードするものはありません

journal.cli.host.install.models.ready.line.model.ready.path = モデルの準備ができました: { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = 無効な{ $literal_1 }={ $literal_2 }。{ $os }/{ $arch }では{ $literal_3 }を使ってください

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = 無効な{ $literal_1 }="{ $value }"。{ $literal_3 }または{ $literal_2 }を使ってください

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = バリアント{ $literal_1 }は{ $os }に対応していません

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = バリアント{ $literal_1 }は{ $os }/{ $arch }に対応していません

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = バリアント{ $literal_1 }は{ $os }に対応していません

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = バリアント{ $literal_1 }は{ $os }/{ $arch }に対応していません

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = バリアント{ $literal_1 }は{ $os }に対応していません

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = バリアント{ $literal_1 }は{ $os }/{ $arch }に対応していません

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = rf-detrのファイル: 同梱の{ $literal_2 } { $version }エンジン ({ $literal_3 })と{ $literal_4 } nano { $literal_5 }の重み ({ $literal_3 })を検証しています。{ $literal_1 }を参照してください。

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = 物体検出は利用できません。ジャーナルを修復するか再インストールしてください。{ $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = 音声のインストールはすでに実行中です。完了するまでお待ちください

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = 同梱ファイルの検証に失敗しました: { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = parakeetのインストールを確認中: { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = parakeetのインストールは別の対象に対してすでに実行中です

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = parakeetのインストールに失敗しました

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = parakeetのインストールの確認がタイムアウトしました

journal.cli.host.install.models.usage = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = { $provider }のインストールに失敗しました

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = ローカルモデルのファイル: { $literal_2 }から{ $literal_4 }ランタイム ({ $literal_7 }。{ $literal_6 }ビルドには{ $literal_5 }ライセンスのランタイムコンポーネントも含まれます)とモデル ({ $literal_3 })をダウンロードしています。{ $literal_1 }を参照してください。

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = ローカル思考では、必要なときに{ $literal_2 }からモデルと画像認識プロジェクター ({ $literal_3 })をダウンロードします。ランタイムはジャーナルに含まれています。{ $literal_1 }を参照してください。

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = ローカル思考では、{ $literal_2 }からモデル ({ $literal_3 })をダウンロードします。{ $literal_4 }ランタイムはジャーナルに含まれています。{ $literal_1 }を参照してください。

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = windowsでは{ $literal_2 }とその音声認識モデルがジャーナルに含まれているため、インストールは不要です。{ $literal_1 }を参照してください。

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 }はmacでは動作しません。macでは代わりに{ $literal_2 }モデルで文字起こしします。

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 }はジャーナルに同梱されています。実行できるようになる前に、ジャーナルが{ $literal_2 }から音声認識モデル ({ $literal_4 })をこのジャーナルのプロバイダーキャッシュに取得します。{ $literal_1 }を参照してください。

journal.cli.host.install.provider.help = usage: { $syntax }{ $line_break }{ $line_break }プロバイダーのランタイムをインストールまたは再試行します。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }インストールするプロバイダー: 「{ $literal }」または「{ $literal_7 }」。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = ローカルのフィンガープリントの振り分けにtarget_fingerprint_sha256がありません

journal.cli.host.install.provider.observe.existing.with.different.target = { $provider }のインストールは、対象が異なる別のインストールに置き換えられました。元のインストールの結果は不明です。ステータスの出力は、置き換え後のインストールのものです。

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = { $provider }のインストールは別の対象に対してすでに実行中です

journal.cli.host.install.provider.observe.existing.with.target.absent = 現在のステータスに対象がないため、{ $provider }のインストールの進行状況を確認できなくなりました。このインストールの結果は不明です。

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = { $provider }のインストールの確認がタイムアウトしました

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = { $provider }のインストールを確認中: { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = parakeetはすでにインストール済みです

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = 対応していないプロバイダー{ $provider }。対応: { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = ローカルはすでにインストール済みです

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = 保存済みの{ $provider }インストール状態を読み取れませんでした: { $error }

journal.cli.host.install.provider.usage = usage: { $syntax }{ $line_break }

journal.cli.host.installation.executable = 現在の実行ファイルを解決できませんでした: { $error }

journal.cli.host.installation.executable.parent = 現在の実行ファイルに親ディレクトリがありません

journal.cli.host.installation.recovery = このインストールを検証できませんでした。{ $line_break }`{ $setup }`を実行して確認してください。セットアップが正常に完了したら、もう一度お試しください。{ $line_break }詳細: { $detail }

journal.cli.host.installation.root = { $directory }からインストールのアイデンティティルートを解決できませんでした

journal.cli.host.logs.count = 無効な件数: { $detail }

journal.cli.host.logs.follow.descriptor = { $path }のカタログ作成に失敗しました: 追従中に動作ログの記述子が変更されました

journal.cli.host.logs.follow.empty = ログファイルは見つかりませんでした。

journal.cli.host.logs.follow.failed = { $path }の{ $operation }に失敗しました

journal.cli.host.logs.follow.root = { $path }のカタログ作成に失敗しました: ジャーナルのルートが利用できません

journal.cli.host.logs.follow.source = { $path }の{ $operation }に失敗しました: { $source }

journal.cli.host.logs.grep.compile = 正規表現パターンをコンパイルできませんでした

journal.cli.host.logs.grep.invalid = バイトオフセット{ $offset }に無効な正規表現パターンがあります

journal.cli.host.logs.grep.unsupported = バイトオフセット{ $offset }に対応していない正規表現機能「{ $family }」があります

journal.cli.host.logs.health.error = 状態ログ: { $detail }

journal.cli.host.logs.health.usage = { $command }: エラー: { $detail }

journal.cli.host.logs.service.empty = === サービスログ === (動作ログのファイルなし)

journal.cli.host.logs.service.error = サービスログ: { $detail }

journal.cli.host.logs.service.heading = === サービスログ ===

journal.cli.host.logs.service.operation = { $operation }に失敗しました: { $source }

journal.cli.host.logs.service.unsupported = エラー: 対応していないプラットフォーム「{ $platform }」

journal.cli.host.logs.since.invalid = 無効な時刻: 「{ $input }」。例: { $examples }

journal.cli.host.logs.since.overflow = Pythonの整数が大きすぎてCの整数に変換できません

journal.cli.host.main.windows.service.admission.failed = windowsサービスの受け入れ判定に失敗しました: { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }: { $path }の{ $line }行目に無効な{ $literal_json }があります: { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity }はこのビルドに組み込まれていません

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: 不明な結果{ $value }

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: 不明なツール{ $value }

journal.cli.host.mcp.activity.bytes = { $space_4 }バイト:{ $space_3 }  { $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }作成日時:   { $created }

journal.cli.host.mcp.activity.help = usage: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }接続が何を要求し、各リクエストがどう終わったかを表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }Bearerトークン接続のみをラベルで絞り込む{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }{ $term }接続のみをクライアントIDで絞り込む{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }{ $flag }と併用し、1つのクライアントIDに複数の許可があるときに指定する{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }このツールへのリクエストのみ{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }この結果で終わったリクエストのみ{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }この日以降{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }この日以前 (当日を含む){ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }最大N件のリクエスト (1～1000、デフォルト: 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }{ $term_25 }で出力する{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
   *[other] 調べた{ $examined }件の項目に一致するものは見つかりませんでした。さらに前の項目が存在する可能性があります。
}

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = 残っている{ $literal_mcp }のアクティビティに一致するものはありません。

journal.cli.host.mcp.activity.origin = { $space_4 }発信元:{ $space_2 }   { $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = さらに表示するには{ $literal_limit }を増やすか、{ $literal_day_from }/{ $literal_day_to }の範囲を狭めてください。

journal.cli.host.mcp.activity.reason = { $space_4 }理由:{ $space_2 }     { $reason }

journal.cli.host.mcp.activity.record = { $space_4 }項目:{ $space_2 }     { $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }リクエスト: { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }リクエスト: (引数が項目の上限を超えたため保存されませんでした)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }リクエスト: (スキーマ1: 未保存)

journal.cli.host.mcp.activity.result = { $count_quantity ->
   *[other] { $space_4 }結果:{ $space_2 }     { $count }件、ハッシュ{ $digest }
}

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
   *[other] { $space_4 }結果:{ $space_2 }     { $count }件、ハッシュ{ $digest }、対象{ $targets }
}

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
   *[other] { $space_4 }結果:{ $space_2 }     { $count }件、ハッシュ{ $digest }、対象{ $targets }、...
}

journal.cli.host.mcp.activity.schema.connection = (スキーマ1: 接続は残っていません)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
   *[other] 調べた{ $examined }件のうち{ $shown }件を表示しました。{ $counts }
}

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
   *[other] 調べた{ $examined }件のうち{ $shown }件を表示しました (さらに前の項目が存在する可能性があります)。{ $counts }
}

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
   *[other] 範囲内の{ $count }件の項目を解析できなかったため、上の件数には含まれていません。
}

journal.cli.host.mcp.connect.clients.footer = 求められたら、ブラウザでペアリングコードを入力して権限を選んでください。

journal.cli.host.mcp.connect.clients.heading = このコンピューター上のコーディングエージェントを接続:

journal.cli.host.mcp.connect.help = usage: { $syntax }{ $line_break }{ $line_break }ローカルのコーディングエージェントの接続方法を表示し、ローカル{ $term }の準備状況を確認します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }機械可読な{ $json_term }を出力する{ $line_break }

journal.cli.host.mcp.connect.local.config.error = ローカル{ $term }: { $url } (ジャーナルの構成を読み取れませんでした)

journal.cli.host.mcp.connect.local.disabled = ローカル{ $term }: { $url } (エージェント画面でオフ)

journal.cli.host.mcp.connect.local.listening = ローカル{ $term }: { $url } (接続を待ち受けています)

journal.cli.host.mcp.connect.local.not.running = ローカル{ $term }: { $url } (実行中ではありません。{ $up_cmd }でジャーナルを起動するか、journalアプリを開いてください。)

journal.cli.host.mcp.connect.local.port.in.use = ローカル{ $term }: { $url } (ポート{ $port }が別のプログラムに使われています)

journal.cli.host.mcp.connect.local.unreachable = ローカル{ $term }: { $url } (実行中と報告されましたが、応答しませんでした)

journal.cli.host.mcp.connect.not.compiled = { $cmd }はこのビルドに組み込まれていません

journal.cli.host.mcp.connect.pairing.closed = ペアリングの受付時間: 終了しています。ペアリングコードを取得するには、ジャーナルのエージェント画面を開いてください:

journal.cli.host.mcp.connect.pairing.locked = ペアリングの受付時間: 試行回数が多すぎるためロックされています。新しいペアリングコードを取得するには、ジャーナルのエージェント画面を開いてください:

journal.cli.host.mcp.connect.pairing.open = ペアリングの受付時間: 受付中 (有効期限: { $expires_at })

journal.cli.host.mcp.connect.pairing.other.door = ペアリングの受付時間: 現在のペアリングコードは別の経路用です。ローカルのペアリングコードを取得するには、ジャーナルのエージェント画面を開いてください:

journal.cli.host.mcp.connect.pairing.unavailable = ペアリングの受付時間: 利用できません ({ $oauth_term }ストアを読み取れませんでした)

journal.cli.host.mcp.connect.remote.heading = ほかの有効な{ $term }経路:

journal.cli.host.mcp.connect.uninitialized = このコンピューターでは、まだジャーナルがセットアップされていません。先に{ $setup_cmd }を実行してください。

journal.cli.host.mcp.help = usage: { $syntax }{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $line_break }サブコマンド:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term }エンドポイントを実行する{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }このコンピューター上のエージェント用の接続を実行する{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term }エンドポイントの状態を表示する{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term }のBearerトークンを管理する{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }エージェントのペアリングコードを管理する{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }登録済みの{ $term_16 }クライアントを管理する{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }接続の権限を管理する{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }接続が何を要求し、各リクエストがどう終わったかを表示する{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }ポートを開かずに{ $term }読み取りを1回呼び出す{ $line_break }

journal.cli.host.mcp.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $line_break }サブコマンド:{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }ローカルのコーディングエージェントの接続方法を表示し、ローカル{ $term }の準備状況を確認する{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term }エンドポイントを実行する{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }このコンピューター上のエージェント用の接続を実行する{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term }エンドポイントの状態を表示する{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term }のBearerトークンを管理する{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }エージェントのペアリングコードを管理する{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }登録済みの{ $term_16 }クライアントを管理する{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }接続の権限を管理する{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }接続が何を要求し、各リクエストがどう終わったかを表示する{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }ポートを開かずに{ $term }読み取りを1回呼び出す{ $line_break }

journal.cli.host.mcp.local.door.help = usage: { $syntax }{ $line_break }{ $line_break }このコンピューター上のエージェント用の接続を実行する{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door }はこのビルドに組み込まれていません

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcpのlocal-doorの実行に失敗しました: { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = usage: { $syntax }{ $line_break }{ $line_break }登録済みの{ $term }クライアントを管理します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }{ $line_break }サブコマンド:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }登録済みの{ $term }クライアントを一覧表示する{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }登録済みの{ $term }クライアントを取り消す{ $line_break }

journal.cli.host.mcp.oauth.list.help = usage: { $syntax }{ $line_break }{ $line_break }登録済みの{ $term }クライアントを一覧表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth }はこのビルドに組み込まれていません

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: 該当する{ $literal_oauth }クライアントはありません

journal.cli.host.mcp.oauth.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }登録済みの{ $term }クライアントを取り消します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }取り消すクライアント{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = { $literal_oauth }クライアント{ $client_id }を取り消しました。

journal.cli.host.mcp.pairing.at.expires.at = 有効期限: { $expires_at }

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = 自分のドメインでのみ動作します。

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = このコンピューター上のエージェントでのみ動作します。

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = このコンピューター上のエージェントでのみ動作します。別の方法でエージェントを接続するには、{ $literal_door } lan、{ $literal_solstone_me }、またはhostnameを使ってください。

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = 同じネットワークのエージェントでのみ動作します。

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = { $literal_solstone_me }経由でのみ動作します。

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: このジャーナルにはホスト名が設定されていません。先にエージェント画面で設定してください。

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: このジャーナルの構成を読み取れませんでした。

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: 取り消す有効なペアリングコードがありません

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = 有効なペアリングコードを取り消しました。

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = 今すぐ保存してください。もう一度表示されることはなく、復旧できません:

journal.cli.host.mcp.pairing.generate.help = usage: { $syntax }{ $line_break }{ $line_break }エージェント用のペアリングコードを生成します (10分間、1回限り有効)。1回だけ表示されます。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }コードが使える場所 (デフォルト: { $literal }、このコンピューター上のエージェント){ $line_break }

journal.cli.host.mcp.pairing.generated = ペアリングコードを生成しました (10分間、1回限り有効)。

journal.cli.host.mcp.pairing.help = usage: { $syntax }{ $line_break }{ $line_break }エージェントのペアリングコードを管理します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }{ $line_break }サブコマンド:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }ペアリングコードを生成する{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }現在のペアリングコードを取り消す{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing }はこのビルドに組み込まれていません

journal.cli.host.mcp.pairing.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }現在のペアリングコードを取り消します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.mcp.permission.categories = カテゴリ:       { $categories }

journal.cli.host.mcp.permission.clear.help = usage: { $syntax }{ $line_break }{ $line_break }1つの接続の権限を消去します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }Bearerトークン接続 (ラベルで指定){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }{ $term }接続 (クライアントIDで指定){ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag }と併用し、1つのクライアントIDに複数の許可があるときに指定する{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = 接続{ $connection }の権限を消去しました。

journal.cli.host.mcp.permission.connection = 接続:           { $connection }

journal.cli.host.mcp.permission.generation = 世代:           { $generation }

journal.cli.host.mcp.permission.help = usage: { $syntax }{ $line_break }{ $line_break }接続の権限を管理します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }{ $line_break }サブコマンド:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }すべてまたは1つの接続の権限を表示する{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }1つの接続の権限を設定する{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }1つの接続の権限を消去する{ $line_break }

journal.cli.host.mcp.permission.list.facets.v2 = { $state ->
    [paused] { $connection }{ $tab }世代: { $generation }{ $tab }状態: 一時停止中{ $tab }読み取り: 分野 ({ $facets })
    [active] { $connection }{ $tab }世代: { $generation }{ $tab }状態: アクティブ{ $tab }読み取り: 分野 ({ $facets })
   *[unknown] { $connection }{ $tab }世代: { $generation }{ $tab }状態: 不明{ $tab }読み取り: 分野 ({ $facets })
}

journal.cli.host.mcp.permission.list.none.v2 = { $state ->
    [paused] { $connection }{ $tab }世代: { $generation }{ $tab }状態: 一時停止中{ $tab }読み取り権限なし
    [active] { $connection }{ $tab }世代: { $generation }{ $tab }状態: アクティブ{ $tab }読み取り権限なし
   *[unknown] { $connection }{ $tab }世代: { $generation }{ $tab }状態: 不明{ $tab }読み取り権限なし
}

journal.cli.host.mcp.permission.list.tiles.off = タイル: オフ

journal.cli.host.mcp.permission.list.tiles.on = タイル: オン

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }タイル: オン (読み取りと提案)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }タイル: 読み取り不可

journal.cli.host.mcp.permission.list.tiles.unreadable = タイル: 読み取り不可

journal.cli.host.mcp.permission.list.whole.v2 = { $state ->
    [paused] { $connection }{ $tab }世代: { $generation }{ $tab }状態: 一時停止中{ $tab }読み取り: { $literal_whole_journal }
    [active] { $connection }{ $tab }世代: { $generation }{ $tab }状態: アクティブ{ $tab }読み取り: { $literal_whole_journal }
   *[unknown] { $connection }{ $tab }世代: { $generation }{ $tab }状態: 不明{ $tab }読み取り: { $literal_whole_journal }
}

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = { $literal_mcp }接続の権限は設定されていません。

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = 接続{ $connection }の権限は設定されていませんでした。

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_permission }管理はこのビルドに組み込まれていません

journal.cli.host.mcp.permission.permission.no.permission.configured = 権限:           設定されていません

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: { $categories }からカテゴリを選んでください

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: { $levels }から場所の詳細度を選んでください

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag }には{ $category_flag }が必要です

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = 場所の詳細度: { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = 読み取り:{ $space_7 }読み取り権限は設定されていません

journal.cli.host.mcp.permission.scope.facets = 読み取り範囲:   分野 ({ $facets })

journal.cli.host.mcp.permission.scope.whole = 読み取り範囲:   { $literal_whole_journal }

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet }には{ $flag_preset }または1つ以上の{ $flag_category }が必要です

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }{ $flag }設定時の位置情報の詳細度: { $values } (デフォルト: { $default }){ $line_break }

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }{ $val_everyday }または{ $val_everything }を適用する (利用可能な場合はタイルを含む){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }タイルファイルの読み取りとタイルの提案を許可する ({ $flag_preset }または{ $opt_tiles }を指定しない限りオフ。{ $sub_set }は毎回既存の権限を置き換える){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }{ $flag_preset }または{ $flag_category }の使用時にタイルをオフにする (すべての権限を外すには{ $sub_clear }を使う){ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = usage: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }1つの接続の権限を設定します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }Bearerトークン接続 (ラベルで指定){ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }{ $term }接続 (クライアントIDで指定){ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }{ $flag }と併用し、1つのクライアントIDに複数の許可があるときに指定する{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }この接続が読み取ってよい種類 (種類ごとに繰り返す){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }ジャーナル読み取りをこの分野 (名前指定、複数指定可)に限定する (デフォルト: ジャーナル全体){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = 接続{ $connection }の{ $literal_mcp }読み取り権限を設定しました (世代{ $generation })。

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: { $flag_preset }は{ $flag_category }や{ $flag_places_precision }と併用できません

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: { $values }からプリセットを選んでください

journal.cli.host.mcp.permission.set.tiles.only = 接続{ $connection }の{ $literal_mcp }タイル権限を設定しました。

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: タイル権限はこのビルドに組み込まれていません

journal.cli.host.mcp.permission.show.help = usage: { $syntax }{ $line_break }{ $line_break }すべてまたは1つの接続の権限を表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }Bearerトークン接続 (ラベルで指定){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }{ $term }接続 (クライアントIDで指定){ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag }と併用し、1つのクライアントIDに複数の許可があるときに指定する{ $line_break }

journal.cli.host.mcp.permission.status = { $state ->
    [paused] 状態: 一時停止中
    [active] 状態: アクティブ
   *[unknown] 状態: 不明
}

journal.cli.host.mcp.permission.tiles.off = タイル: オフ

journal.cli.host.mcp.permission.tiles.on = タイル: オン (読み取りと提案)

journal.cli.host.mcp.permission.tiles.unreadable = タイル: 読み取り不可 (オフとして扱われます)

journal.cli.host.mcp.probe.help = usage: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }ポートを開かずに、接続として{ $term_8 }読み取りを1回呼び出します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }Bearerトークン接続 (ラベルで指定){ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }{ $term_16 }接続 (クライアントIDで指定){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }{ $flag_18 }と併用し、1つのクライアントIDに複数の許可があるときに指定する{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }呼び出すツール{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }ツールの引数 ({ $term }オブジェクト){ $line_break }

journal.cli.host.mcp.service.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term }エンドポイントを実行します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = mcpサービスの実行に失敗しました: { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service }はこのビルドに組み込まれていません

journal.cli.host.mcp.status.capability.compiled.in.true = 機能の組み込み: true

journal.cli.host.mcp.status.capability.disabled = 機能: オフ

journal.cli.host.mcp.status.capability.enabled = 機能: オン

journal.cli.host.mcp.status.capability.error = 機能: エラー

journal.cli.host.mcp.status.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term }エンドポイントの状態を表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.mcp.status.lan.disabled = LAN接続: ポート{ $port }でオフ

journal.cli.host.mcp.status.lan.enabled = LAN接続: ポート{ $port }でオン

journal.cli.host.mcp.status.local.disabled = ローカル接続: { $resource }でオフ

journal.cli.host.mcp.status.local.enabled = ローカル接続: { $resource }でオン

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = { $literal_mcp }の機能と構成の状態のみです。サービスの稼働状態は示しません。

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: Bearerトークンの台帳を読み取れませんでした: { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: { $literal_mcp }機能の設定を読み取れませんでした: { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status }はこのビルドに組み込まれていません

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: { $literal_mcp }機能の設定が無効です: { $error }

journal.cli.host.mcp.status.token.count = トークン数: { $count }

journal.cli.host.mcp.status.token.unavailable = トークン数: 利用できません

journal.cli.host.mcp.token.create.help = usage: { $syntax }{ $line_break }{ $line_break }接続用のBearerトークンを作成します。トークンは1回だけ表示されます。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }トークンを使う接続の名前{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = ラベル{ $label }のBearerトークンを作成しました。

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = エージェントが接続する前に許可してください。先に接続したエージェントは、再接続するまで古いツール一覧を使い続けます。

journal.cli.host.mcp.token.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term }のBearerトークンを管理します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }{ $line_break }サブコマンド:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }接続用のBearerトークンを作成する{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }トークンを一覧表示する{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }トークンを取り消す{ $line_break }

journal.cli.host.mcp.token.list.help = usage: { $syntax }{ $line_break }{ $line_break }各トークンのラベルと作成日時を一覧表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.mcp.token.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }指定したラベルのBearerトークンを取り消します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }取り消すトークンのラベル{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = ラベル{ $label }のBearerトークンを取り消しました。

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = このトークンを今すぐ保存してください。もう一度表示されることはなく、復旧できません:

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_token }管理はこのビルドに組み込まれていません

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = 権限を設定するまで、このトークンを使うエージェントに見えるのは{ $literal_save_memory }と{ $literal_recall_memory }だけです。ジャーナルの読み取りにふだん使いのプリセットを適用し、さらに利用可能な場合はタイルの読み取りと提案も含めるには (ジャーナルの読み取りをその分野だけに限定するには{ $literal_facet } NAMEを追加してください。タイルは引き続きジャーナル全体が対象です):

journal.cli.host.mcp.usage = usage: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = usage: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: エラー: { $option }には対応しなくなりました。分野の選択は移動先の{ $term }に指定してください。例: { $path }

journal.cli.host.navigate.help = usage: { $syntax }{ $line_break }{ $line_break }ブラウザを指定したパスへ移動します。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }移動先の{ $term }パス{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = 移動: { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: エラー: { $literal_1 }ソケットが利用できません: { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: エラー: { $literal_1 }リクエストのエンコードに失敗しました: { $error }

journal.cli.host.navigate.usage = usage: { $syntax }{ $line_break }

journal.cli.host.open.help = usage: { $syntax }{ $line_break }{ $line_break }1回限りのリンクを使って、ブラウザでジャーナルを開きます。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }開くページ (デフォルト: /){ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }ブラウザを開かず、1回限りのリンクを表示する{ $line_break }

journal.cli.host.open.mint.could.not.make.link = ジャーナルがリンクを作成できませんでした: { $error }

journal.cli.host.open.mint.could.not.make.link.try = ジャーナルがリンクを作成できませんでした。もう一度お試しください。

journal.cli.host.open.mint.response.from.could.not.be = ジャーナルからの応答を読み取れませんでした。もう一度お試しください。

journal.cli.host.open.run.browser.could.not.be.opened = ここではブラウザを開けませんでした。{ $literal_1 }を付けてこのコマンドを再実行し、表示されたリンクを1分以内に開いてください。

journal.cli.host.open.run.open.it.from.another.computer = 別のコンピューターから開くには、先に{ $literal_1 }経由でジャーナルのポートを転送し、そのターミナルを開いたままにしてください:

journal.cli.host.open.run.open.url.path = ジャーナルを開く: { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = このコンピューターのこのアカウントではジャーナルが実行されていないため、開くものがありません。{ $literal_1 }で起動してください。

journal.cli.host.open.socket.linux.old.running.older.than.this.command = 実行中のジャーナルは、このコマンドより古いバージョンです。{ $literal_1 }のあと{ $literal_2 }で再起動し、もう一度お試しください。

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = このコンピューターのこのアカウントではジャーナルが実行されていないため、開くものがありません。journalアプリを開いて起動してください。

journal.cli.host.open.socket.mac.old.running.older.than.this.command = 実行中のジャーナルは、このコマンドより古いバージョンです。journalアプリを終了して開き直し、もう一度お試しください。

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = このコンピューターのこのアカウントではジャーナルが実行されていないため、開くものがありません。journalアプリから起動して、もう一度お試しください。

journal.cli.host.open.socket.windows.old.running.older.than.this.command = 実行中のジャーナルは、このコマンドより古いバージョンです。journalアプリから再起動して、もう一度お試しください。

journal.cli.host.open.usage = usage: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: エラー: 引数{ $flag }: 引数が1つ必要です

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: エラー: 引数{ $flag }: 引数が1つ必要です

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: エラー: 引数{ $flag }: 無効な整数値です

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: エラー: 引数{ $flag }: 無効な整数値: 「{ $value }」

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: エラー: 引数{ $flag }: 1～65535の範囲である必要があります

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: エラー: 次の引数が必要です: { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: エラー: 認識できない引数: { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: エラー: 認識できない引数: { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: エラー: 引数{ $flag }: 無効な整数値: 「{ $value }」

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: エラー: 引数{ $flag }: 1～65535の範囲である必要があります

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: エラー: 引数{ $flag }: 引数が1つ必要です

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: エラー: パストークンは有効なUnicodeである必要があります

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: エラー: 認識できない引数: { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: エラー: { $name }の後ろに引数が必要です

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: エラー: { $flag }は1～1000の範囲である必要があります

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: エラー: { $name }は空にできません

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: エラー: 不明なオプション{ $other }。指定できるオプション: { $flag }、{ $flag_2 }、{ $flag_3 }、{ $flag_4 }、{ $flag_5 }、{ $flag_6 }、{ $flag_7 }、{ $flag_8 }、{ $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: エラー: { $subcommand }の認識できない引数: { $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: エラー: 無効な{ $term }コマンド: { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: エラー: client-idは空でない有効な{ $term }である必要があります

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: エラー: { $flag } { $argument }の引数はちょうど1つ必要です

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: エラー: 次の引数が必要です: { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: エラー: 無効な{ $term } oauthコマンド: { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: エラー: 次の引数が必要です: { $literal }、{ $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: エラー: 指定できる引数は{ $syntax } (任意)だけです

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: エラー: 無効な{ $term } pairingコマンド: { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: エラー: 次の引数が必要です: { $literal }、{ $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: エラー: 不明な接続方法です。次のいずれかを選んでください: { $literal }、{ $literal_2 }、{ $literal_3 }、{ $literal_4 }

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: エラー: 無効な{ $term } permissionコマンド: { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: エラー: { $flag }が1つ以上必要です

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: エラー: categoryは空にできません

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: エラー: categoryは空でない有効な{ $term }である必要があります

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: エラー: { $flag_preset }、1つ以上の{ $flag_category }、または{ $flag_tiles }を指定してください

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: エラー: { $flag }の後ろに引数が必要です

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: エラー: { $flag }の後ろに引数が必要です

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: エラー: { $flag }の後ろに引数が必要です

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: エラー: { $flag }の後ろに引数が必要です

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: エラー: 分野名は空にできません

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: エラー: 分野名は空でない有効な{ $term }である必要があります

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: エラー: { $flag_no_tiles }には{ $flag_preset }または1つ以上の{ $flag_category }が必要です。すべての権限を外すには{ $sub_clear }を使ってください

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: エラー: 場所の詳細度は空にできません

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: エラー: 場所の詳細度は空でない有効な{ $term }である必要があります

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: エラー: { $flag }は1回だけ指定できます

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: エラー: プリセットは空でない有効な{ $term }である必要があります

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: エラー: { $flag }は1回だけ指定できます

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: エラー: { $flag_tiles }と{ $flag_no_tiles }は併用できません

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: エラー: 次の引数が必要です: { $literal }、{ $literal_2 }、{ $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: エラー: { $flag }が必要です

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: エラー: { $flag }の後ろに引数が必要です

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: エラー: { $flag }の後ろに引数が必要です

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: エラー: { $flag }が必要です

journal.cli.host.parser.mcp.required.v2 = { $command }: エラー: 次の引数が必要です: { $literal_0 }、{ $literal }、{ $literal_2 }、{ $literal_3 }、{ $literal_4 }、{ $literal_5 }、{ $literal_6 }、{ $literal_7 }、{ $literal_8 }、{ $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: エラー: { $flag }は{ $flag_2 }と併用できません

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: エラー: 作成タイムスタンプは空にできません

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: エラー: 作成タイムスタンプは空でない有効な{ $term }である必要があります

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: エラー: { $flag }の後ろに引数が必要です

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: エラー: { $flag }の後ろに引数が必要です

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: エラー: { $flag }の後ろに引数が必要です

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: エラー: oauthのclient-idは空にできません

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: エラー: oauthのclient-idは空でない有効な{ $term }である必要があります

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: エラー: { $flag }または{ $flag_2 }のどちらかが必要です

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: エラー: { $flag }または{ $flag_2 }のいずれかを指定してください (両方は不可)

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: エラー: トークンラベルは空にできません

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: エラー: トークンラベルは空でない有効な{ $term }である必要があります

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: エラー: 想定外の引数: { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: エラー: 次の引数が必要です: { $literal }、{ $literal_2 }、{ $literal_3 }、{ $literal_4 }、{ $literal_5 }、{ $literal_6 }、{ $literal_7 }、{ $literal_8 }、{ $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: エラー: 無効な{ $term } tokenコマンド: { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: エラー: { $flag } { $argument }の引数はちょうど1つ必要です

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: エラー: ラベルは空でない有効な{ $term }である必要があります

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: エラー: 次の引数が必要です: { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: エラー: 次の引数が必要です: { $literal }、{ $literal_2 }、{ $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: エラー: 認識できない引数: { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: エラー: 無効な選択肢: { $value } ({ $literal }から選択)

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: エラー: 次の引数が必要です: { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: エラー: 認識できない引数: { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: エラー: 引数{ $flag }: 繰り返し指定できません

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: エラー: 引数{ $flag }: 引数が1つ必要です

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: エラー: 引数{ $flag }: 無効な整数値です

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: エラー: 日付は8桁 ({ $argument })である必要があります。指定値: { $value }

journal.cli.host.process.admission = ジャーナルのプロセスの受け入れ判定に失敗しました: { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }: { $path }の読み取りエラー: { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: 有効なペアリングコードがありません

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: 該当する{ $literal_oauth }クライアントはありません

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = スーパーバイザーを起動できませんでした: { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = スーパーバイザーの停止に失敗しました: cause={ $cause }、readiness={ $readiness }、self_heartbeat={ $self_heartbeat }、identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: ラベル{ $label }のBearerトークンはすでに存在します

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: 無効なラベル: { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: ラベル{ $label }のBearerトークンは存在しません

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: oauthストアを参照できませんでした: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: トークンストアを参照できませんでした: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp }: 複数の{ $literal_oauth }許可が{ $literal_client_id } { $client_id }に一致しました。{ $literal_created } { $timestamp_arg }を指定してください

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: ラベル{ $label }のBearerトークンは存在しません

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: { $literal_client_id } { $client_id }に一致する{ $literal_oauth }許可が見つかりませんでした

journal.cli.host.schedule.help = usage: { $syntax }{ $line_break }{ $line_break }スケジュール済みのタスクを表示します{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }デバッグログをオンにする{ $line_break }

journal.cli.host.schedule.usage = usage: { $syntax }{ $line_break }

journal.cli.host.sense.help = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }届いたファイルを順次処理するか、特定の日のファイルを処理します{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }待ち受ける代わりに指定した日 ({ $argument }形式)のファイルを処理する{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }{ $flag }使用時の画面説明の最大同時実行数 (デフォルト: 1){ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }既存の画面または音声の出力のうち、元のファイルがまだここにあるものを削除して再処理する ({ $flag }が必要){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }指定した区間に絞り込む ({ $argument_19 }形式、{ $flag }が必要){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }指定したストリームに絞り込む ({ $flag }が必要){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }変更を加えずに、処理 ({ $flag_14 }指定時は削除)される内容を表示する{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }デバッグログをオンにする{ $line_break }

journal.cli.host.sense.help.unfinished = { $spaces_2 }{ $option }{ $spaces_10 }{ $flag } { $kinds }と一緒に使うと、文字起こしまたは説明がまだないものの処理を終わらせ、残りはそのまま残す

journal.cli.host.sense.sense.batch.failed = senseのバッチ処理に失敗しました: { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = senseの親プロセス消失時の受け入れ判定に失敗しました: { $error }

journal.cli.host.sense.service.sense.service.failed = senseサービスの実行に失敗しました: { $class }

journal.cli.host.sense.usage = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = エラー: 想定外の引数「{ $text }」。ポートは{ $flag } { $port }として指定してください

journal.cli.host.service.argument.range = エラー: 想定外の引数「{ $text }」。1～65535のポートを{ $flag } { $argument }として指定してください

journal.cli.host.service.argument.unexpected = エラー: 想定外の引数「{ $text }」。ポートは{ $flag } { $argument }として指定してください

journal.cli.host.service.conflicting.absent.systemd.state = { $systemd }の不在状態が矛盾しています

journal.cli.host.service.could.not.clear.the.service.s.ready.state = サービスの準備完了状態を消去できませんでした: { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = { $path }から{ $solstone }のインストールを見つけられませんでした

journal.cli.host.service.could.not.resolve.journal = ジャーナルを解決できませんでした

journal.cli.host.service.could.not.resolve.the.solstone.executable = { $solstone }の実行ファイルを解決できませんでした: { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = 保存済みのインストールを検証できませんでした: { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = { $solstone }のインストールを検証できませんでした: { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = { $solstone }のセットアップストレージを検証できませんでした: { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = サービスがこのジャーナルを使っているか確認できませんでした。保存済みの場所を更新するには「{ $setup }」を実行してください。

journal.cli.host.service.create.service.directory = サービスディレクトリを作成できませんでした: { $source }

journal.cli.host.service.create.service.health.directory = サービスのシステム状態ディレクトリを作成できませんでした: { $source }

journal.cli.host.service.duplicate.systemd.property = 重複した{ $systemd }プロパティ: { $key }

journal.cli.host.service.entry.is.not.a.regular.file = 項目が通常のファイルではありません

journal.cli.host.service.error.details = エラー: { $detail }

journal.cli.host.service.executable.parent = 実行ファイルの親ディレクトリがありません

journal.cli.host.service.incomplete.systemd.property.set = 不完全な{ $systemd }プロパティセット

journal.cli.host.service.inspect.launchd.directory = { $launchd }ディレクトリを調べられませんでした: { $error }

journal.cli.host.service.inspect.service.directory = サービスディレクトリを調べられませんでした: { $error }

journal.cli.host.service.inspect.service.health.directory = サービスのシステム状態ディレクトリを調べられませんでした: { $error }

journal.cli.host.service.inspect.service.journal.root = サービスのジャーナルのルートを調べられませんでした: { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = ジャーナルのフォルダを切り替えている間にインストールが変わりました

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd }はアンロード要求を受け入れましたが、サービスがまだ存在しています

journal.cli.host.service.launchd.directory.is.not.a.real.directory = { $launchd }ディレクトリが実体のあるディレクトリではありません

journal.cli.host.service.launchd.observation.was.not.utf = { $launchd }の確認結果がUTF-8ではありません

journal.cli.host.service.launchd.omitted.or.malformed.arguments = { $launchd }の引数が省略されているか形式が正しくありません

journal.cli.host.service.launchd.omitted.the.runtime.state = { $launchd }の出力にランタイム状態が含まれていません

journal.cli.host.service.malformed.systemd.property = 形式が正しくない{ $systemd }プロパティ

journal.cli.host.service.manager.disable.service = サービスを無効にできませんでした: { $result }

journal.cli.host.service.manager.disable.stale.service = 古いサービスを無効にできませんでした: { $result }

journal.cli.host.service.manager.enable.service = サービスを有効にできませんでした: { $result }

journal.cli.host.service.manager.load.installed.service = インストール済みのサービスを読み込めませんでした: { $result }

journal.cli.host.service.manager.load.service = サービスを読み込めませんでした: { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = ジャーナルのフォルダ変更後にサービスを読み込めませんでした: { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = ジャーナルのフォルダ変更後にサービスを再読み込みできませんでした: { $result }

journal.cli.host.service.manager.reload.systemd = systemdを再読み込みできませんでした: { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = 経路修復のためにsystemdを再読み込みできませんでした: { $result }

journal.cli.host.service.manager.request.launchd.unload = launchdアンロードを要求できませんでした: { $result }

journal.cli.host.service.manager.restart.service = サービスを再起動できませんでした: { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = 経路修復のためにサービスを再起動できませんでした: { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = ジャーナルのフォルダ変更後に起動できませんでした: { $result }

journal.cli.host.service.manager.start.service = サービスを起動できませんでした: { $result }

journal.cli.host.service.manager.stop.service = サービスを停止できませんでした: { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = ジャーナルのフォルダ変更前にサービスを停止できませんでした: { $result }

journal.cli.host.service.manager.stop.service.before.restart = 再起動前にサービスを停止できませんでした: { $result }

journal.cli.host.service.manager.stop.stale.service = 古いサービスを停止できませんでした: { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = 古いlaunchdサービスをアンロードできませんでした: { $result }

journal.cli.host.service.manager.unload.stale.service = 古いサービスをアンロードできませんでした: { $result }

journal.cli.host.service.metadata = メタデータ: { $error }

journal.cli.host.service.open.your.journal = ジャーナルを開く: { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = ジャーナルを開く: { $open }

journal.cli.host.service.port.invalid = エラー: ポート「{ $value }」は無効です

journal.cli.host.service.preserved.service.unit = サービスユニット{ $path }を保持しました

journal.cli.host.service.read = 読み取り: { $error }

journal.cli.host.service.ready.timeout = 120秒以内にサービスの準備ができませんでした

journal.cli.host.service.recheck.stale.launchd.unit = 古い{ $launchd }ユニットを再確認できませんでした: { $error }

journal.cli.host.service.refused.agent.other = `{ $command }`は実行されませんでした: このlaunch agentはジャーナルが管理しているものではありません。ジャーナルは何も変更していません。

journal.cli.host.service.refused.agent.program = `{ $command }`は実行されませんでした: このlaunch agentのプログラムはジャーナルのランチャーではありません。ジャーナルは何も変更していません。

journal.cli.host.service.refused.file = `{ $command }`は実行されませんでした: { $path }はジャーナルが作成したサービスファイルではありません。ジャーナルは何も変更していません。

journal.cli.host.service.refused.restart.agent = 意図したものであれば、自分で`{ $step }`を使ってサービスを再起動してください。

journal.cli.host.service.refused.restart.unit = 意図したものであれば、自分で`{ $step }`を使ってサービスを再起動し、そのあと`{ $check }`で実行中のビルドを確認してください。

journal.cli.host.service.refused.run = 意図したものであれば、自分で`{ $step }`を実行してください。

journal.cli.host.service.refused.unit.dropin = `{ $command }`は実行されませんでした: ユニットに、ジャーナルが書いていないドロップインがあります。ジャーナルは何も変更していません。

journal.cli.host.service.refused.unit.file = `{ $command }`は実行されませんでした: ユニットファイルはジャーナルが管理しているものではありません。ジャーナルは何も変更していません。

journal.cli.host.service.refused.unit.launcher = `{ $command }`は実行されませんでした: ユニットの{ $exec_start }はジャーナルのランチャーではありません。ジャーナルは何も変更していません。

journal.cli.host.service.refused.unit.name = `{ $command }`は実行されませんでした: この名前には別のユニットが応答します。ジャーナルは何も変更していません。

journal.cli.host.service.refused.unit.state = `{ $command }`は実行されませんでした: ユニットが想定外の状態にあります。ジャーナルは何も変更していません。

journal.cli.host.service.remove.service.unit = サービスユニットを削除できませんでした: { $error }

journal.cli.host.service.remove.stale.launchd.unit = 古い{ $launchd }ユニットを削除できませんでした: { $error }

journal.cli.host.service.removed = { $path }を削除しました

journal.cli.host.service.removed.stale.launchd.plist = 古い{ $launchd }のplist { $path }を削除しました

journal.cli.host.service.removed.stale.service.registration = 古いサービス登録を削除しました

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = 経路修復のサービスランチャーが実行可能な通常のファイルではありません

journal.cli.host.service.route.repair.service.launcher.is.unavailable = 経路修復のサービスランチャーが利用できません: { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = 経路修復のサービスユニットのコマンド末尾が無効です

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = 経路修復のサービスユニットの{ $exec_start }が無効です

journal.cli.host.service.route.repair.service.unit.has.no.execstart = 経路修復のサービスユニットに{ $exec_start }がありません

journal.cli.host.service.route.repair.service.unit.is.not.utf = 経路修復のサービスユニットがUTF-8ではありません

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = インストールするには「{ $setup }」または「{ $install }」を実行してください。

journal.cli.host.service.scan.launchd.directory = { $launchd }ディレクトリを走査できませんでした: { $error }

journal.cli.host.service.scan.launchd.entry = { $launchd }項目を走査できませんでした: { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = ジャーナルのフォルダ変更中にサービスがアクティブになりました

journal.cli.host.service.service.command.output.exceeded.kib = サービスのコマンド出力が256 KiBを超えました

journal.cli.host.service.service.command.output.failed = サービスのコマンド出力に失敗しました: { $error }

journal.cli.host.service.service.command.spawn.failed = サービスのコマンドを起動できませんでした: { $error }

journal.cli.host.service.service.command.timed.out = サービスのコマンドがタイムアウトしました

journal.cli.host.service.service.command.wait.failed = サービスのコマンドの待機に失敗しました: { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = サービスディレクトリに安全でない要素が含まれています

journal.cli.host.service.service.directory.escaped.home = サービスディレクトリがホームディレクトリ外に出ています

journal.cli.host.service.service.enabled = サービスは有効です

journal.cli.host.service.service.health.path.is.not.a.real.directory = サービスのシステム状態ディレクトリが実体のあるディレクトリではありません

journal.cli.host.service.service.home = サービスホーム: { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = サービスのインストール: ジャーナルを解決できませんでした

journal.cli.host.service.service.install.current.executable.has.no.directory = サービスのインストール: 現在の実行ファイルにディレクトリがありません

journal.cli.host.service.service.install.invalid.installation.identity.arguments = サービスのインストール: インストールのアイデンティティ引数が無効です: { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = サービスのインストールにはインストールのアイデンティティ引数が必要です

journal.cli.host.service.service.installed = サービス: インストール済み

journal.cli.host.service.service.journal.root.is.not.a.real.directory = サービスのジャーナルのルートが実体のあるディレクトリではありません

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = サービスのランチャーが実行可能な通常のファイルではありません

journal.cli.host.service.service.launcher.is.unavailable = サービスのランチャーが利用できません: { $error }

journal.cli.host.service.service.loaded.into.launchd = サービスが{ $launchd }に読み込まれました

journal.cli.host.service.service.lock = サービスロック: { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = サービス管理はlinuxとmacにのみ対応しています

journal.cli.host.service.service.not.installed = サービス: 未インストール

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = サービスは未インストールです。先に「{ $install }」を実行してください。

journal.cli.host.service.service.path.is.not.utf = サービスパスがUTF-8ではありません

journal.cli.host.service.service.registration.has.no.matching.managed.file = サービス登録に一致する管理対象ファイルがありません

journal.cli.host.service.service.registration.has.no.valid.port = サービス登録に有効なポートがありません

journal.cli.host.service.service.restarted = サービスを再起動しました

journal.cli.host.service.service.started = サービスを起動しました

journal.cli.host.service.service.stderr.reader.panicked = サービスのstderrリーダーでpanicが発生しました

journal.cli.host.service.service.stderr.unavailable = サービスのstderrが利用できません

journal.cli.host.service.service.stdout.reader.panicked = サービスのstdoutリーダーでpanicが発生しました

journal.cli.host.service.service.stdout.unavailable = サービスのstdoutが利用できません

journal.cli.host.service.service.stopped = サービスを停止しました

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = サービスは停止しましたが、準備完了状態を消去できませんでした: { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = 反映前にサービスユニットが変更されました。何も書き込まれていません

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = 操作中にサービスユニットが変更されました。差し替えられたファイルはそのまま残しました

journal.cli.host.service.service.unit.has.no.parent = サービスユニットに親ディレクトリがありません

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = サービスユニットに信頼できるホームディレクトリの上位ディレクトリがありません

journal.cli.host.service.service.unit.publication.failed = サービスユニットの反映に失敗しました: { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = サービスユニットは反映されましたが、永続性が不確かです: { $other }

journal.cli.host.service.service.was.not.installed = サービスはインストールされていませんでした

journal.cli.host.service.sign.in.invalid = エラー: { $flag }には{ $literal }または{ $literal_3 }を指定してください

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = 整理中に古い{ $launchd }のplistが変更されました。{ $path }を保持しました

journal.cli.host.service.state.running = 状態: 実行中 ({ $manager })

journal.cli.host.service.state.stopped = 状態: 停止済み

journal.cli.host.service.subcommand.unknown = 不明なサブコマンド: { $value }。利用可能: { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = { $systemd }の確認結果がUTF-8ではありません

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = 以前のサービスは置き換えの前に停止しませんでした

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = { $solstone }の実行ファイルを含むディレクトリがありません

journal.cli.host.service.unchecked.file = `{ $command }`は{ $path }のサービスファイルを確認できませんでした: { $cause }

journal.cli.host.service.unchecked.registration = `{ $command }`はサービス登録を確認できませんでした: { $cause }

journal.cli.host.service.unit.exceeds.mib = ユニットが1 MiBを超えています

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = ユニットのパスに信頼できるホームディレクトリの上位ディレクトリがありません

journal.cli.host.service.unrecognized.systemd.active.substate.pair = 認識できない{ $systemd }のactive/substateの組み合わせです

journal.cli.host.service.unsafe.service.directory = 安全でないサービスディレクトリ: { $path }

journal.cli.host.service.usage = 使い方: { $syntax }{ $line_break }{ $spaces_7 } { $syntax_4 }{ $spaces_2 }(デフォルト: 5015、{ $term }のみ){ $line_break }{ $spaces_7 } { $syntax_7 }{ $spaces_2 }(再起動。{ $flag }は未インストール時に何もしません){ $line_break }{ $spaces_7 } { $syntax_9 }{ $spaces_29 }(起動と状態表示。サービスがインストール済みであること){ $line_break }{ $spaces_7 } { $syntax_11 }{ $spaces_27 }(停止){ $line_break }

journal.cli.host.service.windows.only = このサービスコマンドはWindowsでのみ利用できます

journal.cli.host.service.wrote = { $path }を書き込みました

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }バインドアドレス:{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: エラー: 引数{ $literal }: 無効な選択肢: 「{ $value }」 ({ $literal_3 }から選択)

journal.cli.host.settings.convey.help = usage: { $syntax }{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }conveyのバインドアドレスとダッシュボード{ $term }の状態を表示する{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.settings.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: エラー: 引数{ $literal }: 無効な選択肢: 「{ $value }」 ({ $literal_3 }から選択)

journal.cli.host.settings.error.unrecognized.arguments = { $command }: エラー: 認識できない引数: { $value }

journal.cli.host.settings.help = usage: { $syntax }{ $line_break }{ $line_break }ローカルのジャーナル設定を管理します{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }conveyの設定を管理する{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }デバッグログをオンにする{ $line_break }

journal.cli.host.settings.open = 開くコマンド:{ $space_6 }{ $command }

journal.cli.host.settings.port.read = エラー: { $path }: { $detail }

journal.cli.host.settings.status.help = usage: { $syntax }{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }機械可読な状態を表示する{ $line_break }

journal.cli.host.settings.url = ダッシュボードURL:{ $space_5 }{ $url }

journal.cli.host.settings.usage = usage: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: エラー: { $detail }

journal.cli.host.setup.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } ({ $term }のみ){ $line_break }

journal.cli.host.spl.help = usage: { $syntax }{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }デバッグログをオンにする{ $line_break }

journal.cli.host.spl.service.spl.service.failed = splサービスの実行に失敗しました: { $class }

journal.cli.host.spl.usage = usage: { $syntax }{ $line_break }

journal.cli.host.start.help = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }ジャーナルのシステム状態を確認します{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term }ポート (0 = 利用可能なポートを自動選択){ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }午前0時の日次処理をオフにする{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 }サーバーを起動しない (デバッグ用に手動で{ $line_break }{ $spaces_21 }実行する){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }プライベートネットワークのリレーを起動しない{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }{ $term }ウェブアプリを起動しない{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }スケジュールエンジンを初期化・実行しない{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }直接の親プロセスが稼働し続けることを要求する{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }通常のジャーナル解決の代わりに、このパスを{ $line_break }{ $spaces_21 }ジャーナルのルートとして使う{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }ペアリング済みデバイスの接続ポート (デフォルト: 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }デバッグログをオンにする{ $line_break }

journal.cli.host.start.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = 最近のジャーナルのアクティビティが見つかったため、別の{ $brand }の起動が待機しています。{ $break_line }その待機中は、この起動を続行しませんでした。{ $break_line }少し待ってから、もう一度お試しください。

journal.cli.host.supervisor.admission.wait.terminal = 別の実行からの最近の定期シグナルが残っています。{ $break_line }その定期シグナルが残っている間、solstoneアプリは起動しませんでした。{ $break_line }少し待ってから、もう一度お試しください。

journal.cli.host.supervisor.admission.wait.unverifiable = 起動状態を確認できませんでした。{ $break_line }少し待ってから、もう一度お試しください。

journal.cli.host.supervisor.already.running = ジャーナルはすでに実行中です。{ $break_line }{ $break_line }実行中のジャーナルを妨げないよう、この起動は控えました。何もする必要はありません。{ $break_line }

journal.cli.host.supervisor.binding.home = ホーム: { $error }

journal.cli.host.supervisor.binding.installation.root = インストールのルート: { $error }

journal.cli.host.supervisor.binding.journal.token = ジャーナルのトークン: { $error }

journal.cli.host.supervisor.binding.owner.storage = アカウントのストレージ: { $error }

journal.cli.host.supervisor.binding.root.token = ルートのトークン: { $error }

journal.cli.host.supervisor.binding.saved.binding = 保存済みの紐付け: { $error }

journal.cli.host.supervisor.binding.unreadable = 保存済みのインストールの紐付けを読み込めませんでした

journal.cli.host.supervisor.help = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }ジャーナルのシステム状態を確認します{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term }ポート (0 = 利用可能なポートを自動選択){ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }午前0時の日次処理をオフにする{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 }サーバーを起動しない (デバッグ用に手動で{ $line_break }{ $spaces_21 }実行する){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }プライベートネットワークのリレーを起動しない{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }{ $term }ウェブアプリを起動しない{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }スケジュールエンジンを初期化・実行しない{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }通常のジャーナル解決の代わりに、このパスを{ $line_break }{ $spaces_21 }ジャーナルのルートとして使う{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }ペアリング済みデバイスの接続ポート (デフォルト: 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }デバッグログをオンにする{ $line_break }

journal.cli.host.supervisor.journal.program.folder = 再インストールまたはアンインストールすると、このプログラムフォルダは削除されます。このフォルダの外にジャーナルの場所を選んでください。ジャーナルがすでにこのフォルダ内にある場合は、journalアプリを終了してください。セットアップが完了している場合は、`{ $stop }`を実行してから`{ $uninstall }`を実行し、成功するまで待ってください。再インストールまたはアンインストールする前に、ジャーナルのフォルダ全体をプログラムフォルダの外へ移動し、そのあと{ $path }を新しい場所に置き換えて`{ $setup }`で新しい場所を選択してください。

journal.cli.host.supervisor.journal.token.mismatch = このインストールを検証できませんでした。{ $line_break }`{ $setup }`を実行して確認してください。セットアップが正常に完了したら、もう一度お試しください。{ $line_break }詳細: 保存済みのインストールの紐付けは別のジャーナルのものです

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor }はサーバー起動コマンドです (ポートを指定)。ライフサイクル操作には{ $service_verb }を使ってください。もしかして: { $requested }？

journal.cli.host.supervisor.recovery.closing = この起動は続行できませんでした。{ $line_break }{ $line_break }前回の実行がまだ終了処理中です。少し待ってから、もう一度お試しください。{ $line_break }{ $line_break }記憶はそのまま残っています。{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = 詳細: ヘルパープロセスの停止を確認できませんでした

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = 詳細: ヘルパープロセスが準備完了前に停止しました

journal.cli.host.supervisor.recovery.identity.establishment = 詳細: ヘルパープロセスを特定できませんでした

journal.cli.host.supervisor.recovery.initial.admission.handshake = 詳細: ヘルパープロセスが時間内に応答しませんでした

journal.cli.host.supervisor.recovery.launch = 詳細: ヘルパープロセスを起動できませんでした

journal.cli.host.supervisor.recovery.retry = この起動は続行できませんでした。{ $line_break }{ $line_break }少し待ってから、もう一度お試しください。{ $line_break }{ $line_break }記憶はそのまま残っています。{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = スーパーバイザーのランタイムが利用できません: { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = スーパーバイザーのサービス出力の取り込みは利用できません: { $error }

journal.cli.host.supervisor.usage = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = このコンピューター上の別のアカウントがジャーナルを実行しているため、起動できません。1台のコンピューターで実行できるジャーナルは1つだけなので、そのアカウントがジャーナルを停止するかログアウトすると起動できます。

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = このコンピューターのポート{ $port }がすでに使われているため (通常は別のアカウントで実行中のジャーナルによるものです)、起動できません。1台のコンピューターで実行できるジャーナルは1つだけです。

journal.cli.host.thinking.chatgpt.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term }のサインイン、トークン、モデルカタログを管理します。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }ブラウザ{ $term_9 }で{ $term }にサインインする{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }サインアウトして有効な{ $term }の認証情報を取り消す{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }現在の{ $term }認証状態を表示する{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }利用可能な{ $term }モデルを一覧表示する{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = usage: { $syntax }{ $line_break }{ $line_break }利用可能な{ $term }モデルを一覧表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }ジャーナルのルート{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }機械可読な{ $term_11 }を出力する{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = usage: { $syntax }{ $line_break }{ $line_break }ブラウザ{ $term_4 }で{ $term }にサインインします。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }ジャーナルのルート{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }デフォルトのブラウザを自動で開かない{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = usage: { $syntax }{ $line_break }{ $line_break }サインアウトし、有効な{ $term }の認証情報を取り消します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }ジャーナルのルート{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }保存済みの認証情報ファイルと登録を削除する{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = usage: { $syntax }{ $line_break }{ $line_break }現在の{ $term }認証状態を表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }ジャーナルのルート{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }機械可読な{ $term_11 }を出力する{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = { $literal_1 }認証サーバーは一時的に利用できません (429または5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = { $literal_1 }認証情報ストアは使用中です

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = { $literal_1 }のリクエストが認証サーバーに拒否されました

journal.cli.host.thinking.credential.chatgpt.request.was.code = { $literal_1 }のリクエストが拒否されました: { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = { $literal_1 }サーバーから形式が正しくないペイロードが返されました ({ $field }がないか無効)

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = { $literal_1 }サーバーから形式が正しくないペイロードが返されました

journal.cli.host.thinking.credential.chatgpt.store.unavailable = ジャーナルは現在{ $literal_1 }のサインインを開けません。少し待ってからもう一度お試しください。繰り返し発生する場合は、このコンピューターのキーストア (linuxのキーリングなど)が実行中で、ロックが解除されていることを確認してください。

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = サーバーから{ $literal_1 }のトークン許可を受け取りましたが、ディスクに保存できませんでした

journal.cli.host.thinking.credential.i.o.during.credential.operation = 認証情報の操作中にI/Oエラーが発生しました: { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = { $literal_1 }認証サーバーとの通信中にネットワークエラーが発生しました

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: 認証情報のストレージが読み取れないか破損しています。「{ $literal_1 }」を実行してください

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = この{ $literal_1 }アカウントは対象外です

journal.cli.host.thinking.help = usage: { $syntax }{ $line_break }{ $line_break }ジャーナルの思考のオプションを選択するか、{ $term }認証を管理します。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }思考のオプション ({ $literal }、{ $literal_10 }、または{ $literal_11 })を設定する{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }{ $term }のサインインとトークンを管理する{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.thinking.run.chatgpt.saved.unlogged = 変更は保存されましたが、ジャーナルはログ項目を確認できませんでした。

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = アカウントが一致しません。「{ $literal_1 }」を実行してください

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = { $literal_1 }へのサインインに失敗しました: { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = { $literal_2 }へのサインインが必要です。「{ $literal_1 }」を実行してください

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = { $literal_1 }にサインインしました。

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = { $literal_1 }からサインアウトしました。

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = { $literal_1 }からサインアウトしました。{ $line_break }サインアウトを完了するには、{ $literal_1 }のアカウント設定でsolstoneの接続を解除してください。

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = プランの利用: 拒否済み

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = 状態: 未サインイン

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = 状態: サインイン中

journal.cli.host.thinking.set.lane.help = usage: { $syntax }{ $line_break }{ $line_break }{ $literal }で使う思考のオプションを設定します。{ $line_break }{ $line_break }位置引数:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }有効にする思考のオプション{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }{ $argument }プロバイダー: { $literal_12 }、{ $literal_13 }、{ $literal_14 }、{ $literal_15 }、または{ $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }クラウド{ $argument }モデル名{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }ジャーナルのルート{ $line_break }

journal.cli.host.thinking.set.lane.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = usage: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = usage: { $syntax }{ $line_break }{ $line_break }サービス、観測値、タスク、頭脳のアクティビティを対話形式で表示します。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }このヘルプを表示して終了する{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }詳細出力をオンにする{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }デバッグ出力をオンにする{ $line_break }

journal.cli.host.top.usage = usage: { $syntax }{ $line_break }

journal.cli.host.up.help = usage: { $syntax }{ $line_break }{ $line_break }インストール済みのジャーナルサービスが実行中でない場合に起動し、準備ができるまで待ちます。{ $line_break }{ $line_break }オプション:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }このヘルプを表示して終了する{ $line_break }

journal.cli.host.usage.commands = 使い方:{ $line_break }{ $commands }

journal.cli.host.warm.development = GAPは開発用レイアウトでビルドされていないため実行されなかった同じ階層のコンポーネントです。名前は報告されますが、warmは失敗扱いになりません。

journal.cli.host.warm.inventory = Warmはホストのmaturin { $bindings }パッケージング定義で宣言された{ $count }個のネイティブバイナリを確認します。

journal.cli.host.warm.linux.dynamic = Linuxでは、{ $solstone_core_speakers_analyze }と{ $solstone_core_vad_analyze }は同梱の{ $onnx }を動的に読み込み、{ $solstone_core_vulkan_probe }はホストの{ $vulkan }ローダーを動的に読み込みます。Warmはそれらのローダー解決と起動を確認します。{ $solstone_core_describe }はここでは静的とも動的とも主張しません。wheel検証で禁止されるのは動的にリンクされた{ $ffmpeg }だけです。

journal.cli.host.warm.linux.static = Linuxでは、{ $solstone_core }、{ $solstone_core_journal }、{ $solstone_retention }、{ $solstone_core_sol }、{ $solstone_core_depict }は静的リンクされたmuslです。Warmはそれらが起動して自身のコードに到達することを確認します。確認すべき動的ローダー解決はありません。

journal.cli.host.warm.mac = macOSでは、すべてのMach-Oが{ $library }にリンクします。この性質は空ではありませんがLinuxとは異なり、warmでは署名、検疫、{ $dyld }の失敗が検出されます。

journal.cli.host.warm.platforms = プラットフォーム制限付きのwarm行: { $rows }。適用対象にこのホストが含まれない場合はNOT APPLICABLEと報告され、warmは失敗扱いになりません。

journal.cli.host.warm.repair.development = { $space_2 }修復: 設定済みの開発環境でこのクレートをビルドしてください。

journal.cli.host.warm.repair.execution = { $space_2 }修復: 報告されたホスト実行エラーを修復し、必要であれば所有元のホストツールを再インストールしてください。

journal.cli.host.warm.repair.missing = { $space_2 }修復: この環境を作成したインストーラー種別で、所有元のホストツールを再インストールまたはアップグレードしてください。

journal.cli.host.warm.repair.platform = { $space_2 }修復: このプラットフォームでは修復は不要です。

journal.cli.host.warm.row.development = GAP { $binary }: 開発用実行ファイルの隣に{ $path }がありません

journal.cli.host.warm.row.executable = CANNOT LOAD { $binary }: 現在の実行ファイルを解決できません: { $error }

journal.cli.host.warm.row.exit = RAN { $binary }: 終了コード{ $code }を返しました

journal.cli.host.warm.row.library = CANNOT LOAD { $binary }: 共有ライブラリ{ $library }を読み込めませんでした

journal.cli.host.warm.row.missing = MISSING { $binary }: 実行中の実行ファイルの隣に{ $path }がありません

journal.cli.host.warm.row.no.code = CANNOT LOAD { $binary }: 終了コードなしで終了しました

journal.cli.host.warm.row.platform = NOT APPLICABLE { $binary }: Linux専用バイナリのため、このプラットフォームでは該当なし

journal.cli.host.warm.row.signal = CANNOT LOAD { $binary }: シグナル{ $signal }で終了しました

journal.cli.host.warm.row.spawn = CANNOT LOAD { $binary }: { $path }を起動できませんでした: { $error }

journal.cli.host.warm.summary = { $quantity ->
   *[other] 概要: 実行{ $ran }件、不足{ $missing }件、読み込み不可{ $cannot_load }件、GAP { $gaps }件、該当なし{ $not_applicable }件。
}

journal.cli.host.warm.unresolved = { $space_2 }未解決のライブラリ: { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = 引き継いだインストールにジャーナルのパスがありません

journal.cli.host.windows.service.background.service.is.not.installed = バックグラウンドサービスはインストールされていません

journal.cli.host.windows.service.background.service.stopped = バックグラウンドサービスは停止済み

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = ジャーナルのバックグラウンド実行を変更できませんでした。{ $break_line }`{ $command_solstone_journal_service_status }`を実行して確認してください。{ $break_line }詳細: { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = ジャーナルのバックグラウンド実行を確認できませんでした。{ $break_line }少し待ってからもう一度お試しください。失敗が続く場合は、以下の詳細を添えてサポートに問い合わせてください。{ $break_line }詳細: { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = アンインストール前の期限が範囲外です

journal.cli.host.windows.service.cannot.identify.one.running.service.task = 実行中のサービスタスクを1つに特定できません

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = タスクの成果物ディレクトリを解決できません

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = 完全なアンインストールには引き継いだインストールIDが必要です

journal.cli.host.windows.service.could.not.clear.prior.update.intent = 以前の更新依頼を消去できませんでした: { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = { $literal_windows }のサインイン再開を消去できませんでした: { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = 更新依頼を処理できませんでした: { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = 現在の実行ファイルを調べられませんでした: { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = インストールの紐付けを読み込めませんでした: { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = ホームディレクトリが見つかりませんでした: { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = { $literal_windows }のサインイン再開を準備できませんでした: { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = 更新依頼の記録を読み取れませんでした: { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = 実行ファイルのディレクトリからアイデンティティのルートを解決できませんでした

journal.cli.host.windows.service.could.not.resolve.root.token = ルートのトークンを解決できませんでした: { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = アンインストールのルートを解決できませんでした

journal.cli.host.windows.service.could.not.retrieve.user.sid = ユーザーの{ $literal_sid }を取得できませんでした: { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = 更新依頼の記録を書き込めませんでした: { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = 直接ワーカー停止要求: { $termination }。直接ワーカー確認結果: { $observed }

journal.cli.host.windows.service.error.invalid.port = エラー: ポート「{ $port }」は無効です

journal.cli.host.windows.service.installation.identity.census.is.unreadable = インストールのアイデンティティ棚卸しを読み取れません

journal.cli.host.windows.service.installation.provider.location.is.unavailable = インストールプロバイダーの場所が利用できません

journal.cli.host.windows.service.installed.command.contains.invalid.text = インストールされたコマンドに無効なテキストが含まれています

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = インストールされたタスクの操作が読み戻し結果と一致しませんでした

journal.cli.host.windows.service.is.registered.expected = { $registered }が登録されていますが、想定は{ $expected }です

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = 別のジャーナルインストールに属しています

journal.cli.host.windows.service.it.is.registered.to.another.account = 別のアカウントに登録されています

journal.cli.host.windows.service.it.runs.the.journal.at.expected = { $registered }のジャーナルを実行していますが、想定は{ $journal }です

journal.cli.host.windows.service.journal = ジャーナル: { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = ジャーナルのパスに無効なテキストが含まれています

journal.cli.host.windows.service.native.process.birth.changed = ネイティブプロセスの起動情報が変更されました

journal.cli.host.windows.service.native.process.birth.is.missing = ネイティブプロセスの起動情報がありません

journal.cli.host.windows.service.native.process.pid.is.invalid = ネイティブプロセスのPIDが無効です

journal.cli.host.windows.service.native.windows.directory.is.unavailable = ネイティブの{ $literal_windows }ディレクトリが利用できません

journal.cli.host.windows.service.no.reason = windowsは理由を返しませんでした。

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = スケジューラがタスク実行インスタンスを返しませんでした

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason }。{ $observation }。スケジューラRPCで状態が変更された可能性があります。再確認が必要です

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = 選択したジャーナルは保存済みのインストールの紐付けと異なります

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = サービスが異常終了しました。クリーンアップは未検証のままです

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = サービスのフォワーダーの受け入れ判定が無効です

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = サービスのインストール保護が保存済みの紐付けと異なります

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = サービスの準備状態に正確なネイティブアイデンティティがありません

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = サービスの準備状態にインストール済みのフォワーダーの受け入れ判定がありません

journal.cli.host.windows.service.service.readiness.identity.changed = サービスの準備状態のアイデンティティが変更されました

journal.cli.host.windows.service.service.run.exited.during.admission = サービスの実行が受け入れ判定中に終了しました

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = サービスのスケジューラインスタンスが受け入れ済みのフォワーダーと一致しません

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = サービスの停止期限が過ぎました。クリーンアップは未検証のままです

journal.cli.host.windows.service.service.task.changed.during.run.admission = 実行の受け入れ判定中にサービスタスクが変更されました

journal.cli.host.windows.service.service.task.changed.during.start = 起動中にサービスタスクが変更されました

journal.cli.host.windows.service.service.task.changed.during.stop = 停止中にサービスタスクが変更されました

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = 状態の保存中にサービスタスクが変更されました

journal.cli.host.windows.service.service.task.deletion.was.not.observed = サービスタスクの削除が確認されませんでした

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = サービスタスクは現在のインストールの紐付けと異なります

journal.cli.host.windows.service.service.task.instance.changed.during.stop = 停止中にサービスタスクのインスタンスが変更されました

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = ネイティブハンドルを保持中にサービスタスクのインスタンスが変更されました

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = サービスタスクが存在せず、フォワーダーのクリーンアップを検証できません

journal.cli.host.windows.service.service.task.is.not.installed = サービスタスクはインストールされていません

journal.cli.host.windows.service.stop.before.switching = 別のフォルダに切り替える前にジャーナルを停止してください

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = 停止済み: ジャーナルのバックグラウンド実行は、次回サインイン時に再開します。

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = 停止済み: ジャーナルのバックグラウンド実行は、起動するかjournalアプリを開くまでオフのままです。

journal.cli.host.windows.service.supervisor.readiness.not.ready = スーパーバイザーの準備状況: 準備未完了

journal.cli.host.windows.service.supervisor.readiness.ready = スーパーバイザーの準備状況: 準備完了

journal.cli.host.windows.service.switch.changed = 切り替え中にジャーナルのフォルダ設定が変更されました。もう一度試す前に、どのフォルダを使いたいか確認してください。

journal.cli.host.windows.service.switch.check.folder = { $previous }から{ $target }への切り替えを確認できませんでした。どのフォルダを使いたいか確認してから、もう一度選び直してください。解決できない場合はサポートに問い合わせてください。

journal.cli.host.windows.service.switch.config.unreadable = 保存済みのジャーナル設定を読み取れませんでした: { $error }

journal.cli.host.windows.service.switch.folder.missing = そのジャーナルフォルダはありません

journal.cli.host.windows.service.switch.folder.unwritable = windowsでは{ $path }にファイルを保存できないため、そこでジャーナルを実行できません。引き続き{ $current }のジャーナルを使っています。そのフォルダにファイルを保存する権限を取得してから、もう一度お試しください。

journal.cli.host.windows.service.switch.restart = { $target }のジャーナルはまだ停止していません。フォルダを切り替える前にコンピューターを再起動してください。

journal.cli.host.windows.service.switch.returned.not.started = { $target }のジャーナルが起動しなかったため、{ $previous }のジャーナルに戻りましたが、そちらも起動しませんでした。少し待ってから、ジャーナルを起動してください。

journal.cli.host.windows.service.switch.returned.running = { $target }のジャーナルが起動しなかったため、{ $previous }のジャーナルに戻り、実行中です。

journal.cli.host.windows.service.switch.returned.stopped = { $target }のジャーナルが起動しなかったため、{ $previous }のジャーナルに戻りました。切り替える前と同じく停止したままです。

journal.cli.host.windows.service.switch.rollback.failed = ジャーナルが使っているフォルダを確認できませんでした ({ $error })

journal.cli.host.windows.service.switch.stayed = ジャーナルは引き続き{ $target }に設定されています。{ $previous }に戻したい場合は、数分待ってから切り替え直してください。

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRootは利用できません

journal.cli.host.windows.service.task = タスク: { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = 起動前にタスク制御の期限が過ぎました

journal.cli.host.windows.service.task.control.exchange.failed = タスク制御のやり取りに失敗しました: { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = タスク制御のやり取りに失敗しました: ワーカーチャネルが閉じられました

journal.cli.host.windows.service.task.control.exchange.timed.out = タスク制御のやり取りがタイムアウトしました

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = タスク制御の入力がバイト数の上限を超えています

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = タスク制御の出力がバイト数の上限を超えています

journal.cli.host.windows.service.task.control.spawn.failed = タスク制御を起動できませんでした: { $error }

journal.cli.host.windows.service.task.control.stdio.missing = タスク制御の標準入出力がありません

journal.cli.host.windows.service.task.control.worker.exited = タスク制御のワーカーが終了しました

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = タスク操作が矛盾した証拠を返しました

journal.cli.host.windows.service.task.operation.returned.invalid.json = タスク操作が無効な{ $literal_json }を返しました

journal.cli.host.windows.service.task.profile.unconfirmed = 保存済みのサービスタスクのプロファイルを確認できませんでした

journal.cli.host.windows.service.task.request.is.not.a.json.object = タスクリクエストが{ $literal_json }オブジェクトではありません

journal.cli.host.windows.service.task.xml.readback.missing = タスクXMLの読み戻しがありません

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = インストール済みのsolstone.exeがありません

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = 登録済みのタスクに読み取れる定義がありません

journal.cli.host.windows.service.update.intent.record.is.invalid = 更新依頼の記録が無効です

journal.cli.host.windows.service.windows.run.key.was.not.opened = { $literal_windows }のRunキーが開かれませんでした

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = windowsサービスの操作にUnicode以外のテキストが含まれています

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = windowsサービスの操作が保存済みの完全な紐付けと異なります

journal.cli.host.windows.service.windows.service.binding.unavailable = windowsサービスの紐付けが利用できません

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = { $literal_windows }のサインイン再開コマンドがRunキーの上限を超えているか、無効なパスを含んでいます

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = { $literal_windows }のサインイン再開の{ $action }に失敗しました ({ $literal_windows }エラー{ $code })

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = { $literal_windows }のサインイン再開のレジストリ読み戻しが異なっていました

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = ジャーナルが準備完了を報告しなかったため、起動を確認できません。理由を確認するには`{ $command_solstone_journal_service } logs`を実行してください

journal.cli.host.windows.service.your.journal.is.ready = ジャーナルの準備ができました

journal.cli.share.activities = { $day }の{ $facet }のアクティビティを読み取れませんでした: { $detail }

journal.cli.share.activity.missing = { $day }の{ $facet }にアクティビティ「{ $activity }」はありません

journal.cli.share.activity.unmatched = アクティビティ「{ $activity }」は{ $person }と一致しません

journal.cli.share.facets = 分野を一覧表示できませんでした: { $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = usage: { $syntax }{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }人のエンティティID、または一意な名前か別名{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }読み取る日{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }この分野のみ (デフォルト: すべての分野)

journal.cli.share.help.package = usage: { $syntax }{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }人のエンティティID、または一意な名前か別名{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }アクティビティの日付{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }アクティビティの分野{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }アクティビティID

journal.cli.share.help.root = usage: { $syntax }{ $line_break }{ $line_break }関連付けられた人と共有されるアクティビティを探し、共有される内容をプレビューします。{ $line_break }どちらのサブコマンドもジャーナルを読み取るだけです。{ $line_break }{ $line_break }コマンド:{ $line_break }{ $match_command }その人に一致するその日のアクティビティを、1行1 { $json }で一覧表示する{ $line_break }{ $package_command }一致する1件のアクティビティの範囲限定要約パッケージを表示する

journal.cli.share.parse.argument = { $command }: エラー: 認識できない引数「{ $argument }」

journal.cli.share.parse.duplicate = { $command }: エラー: { $flag }が複数回指定されました

journal.cli.share.parse.encoding = { $command }: エラー: 引数は有効な{ $encoding }である必要があります

journal.cli.share.parse.missing = { $command }: エラー: サブコマンドが必要です

journal.cli.share.parse.required = { $command }: エラー: { $option }が必要です

journal.cli.share.parse.unknown = { $command }: エラー: 不明なサブコマンド「{ $argument }」

journal.cli.share.parse.value = { $command }: エラー: { $flag }には値が必要です

journal.cli.share.provider.activity.unavailable = アクティビティの要約は利用できません: { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (クリーンアップ: { $cleanup })

journal.cli.share.provider.child.exit = 終了コード{ $code }

journal.cli.share.provider.child.exit.signal = 終了コード{ $code }、シグナル{ $signal }

journal.cli.share.provider.child.invalid = 無効な子プロセスの応答 ({ $status }): { $detail }。{ $stdin_closed_early_field }{ $early }。{ $stdout_field }{ $out }。{ $stderr_field }{ $err }

journal.cli.share.provider.child.process = プロセスI/Oに失敗しました: { $primary }。{ $status_field }{ $status }。{ $stdin_closed_early_field }{ $early }。{ $stdout_field }{ $out }。{ $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = プロセスI/Oに失敗しました: { $primary }。{ $status_field }{ $status }。{ $stdin_closed_early_field }{ $early }。{ $stdout_field }{ $out }。{ $stderr_field }{ $err }。{ $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = プロトコル{ $reason } ({ $status }): { $detail }。{ $stdin_closed_early_field }{ $early }。{ $stdout_field }{ $out }。{ $stderr_field }{ $err }

journal.cli.share.provider.child.signal = シグナル{ $signal }

journal.cli.share.provider.child.status.unknown = 状態不明

journal.cli.share.provider.child.truncated = { $bytes } [切り詰め済み]

journal.cli.share.provider.child.unavailable = 利用できません

journal.cli.share.provider.child.unexpected = 想定外の子プロセス ({ $status })。{ $stdin_closed_early_field }{ $early }。{ $stdout_field }{ $out }。{ $stderr_field }{ $err }

journal.cli.share.provider.entities.read = エンティティを読み取れませんでした: { $detail }

journal.cli.share.provider.entity.invalid = ジャーナルのエンティティ{ $entity }を読み込めませんでした: { $detail }

journal.cli.share.provider.matching = { $entity }に対する{ $facet }/{ $day }/{ $activity }を照合しています

journal.cli.share.provider.model.unconfigured = モデルがまだ選ばれていません。思考ページで選択してください。

journal.cli.share.provider.person.absent = このジャーナルに「{ $query }」という名前の人はいません

journal.cli.share.provider.person.ambiguous = 「{ $query }」は複数の人を指しています ({ $people })。エンティティIDを使ってください

journal.cli.share.provider.presence.unavailable = 居合わせたことの確認は利用できません: { $detail }

journal.cli.share.provider.segment.unavailable = 区間の要約は利用できません: { $detail }

journal.cli.share.provider.talent.invalid = 処理モジュール「{ $talent }」が無効な{ $json }を返しました: { $error }

journal.cli.share.provider.talent.prepare = 処理モジュール「{ $talent }」: { $detail }

journal.cli.share.provider.talent.timeout.numeric = 構成「{ $talent }」の{ $timeout_s_field }が数値ではありません

journal.cli.share.provider.talent.timeout.range = 構成「{ $talent }」の{ $timeout_s_field }が対応範囲外です

journal.cli.share.provider.talent.tokens = 処理モジュール「{ $talent }」で{ $max_output_tokens_field }が宣言されていません

journal.cli.share.provider.talent.type = 対応していない処理モジュールの種類: { $kind }

journal.cli.share.provider.talent.unfinished = 処理モジュール「{ $talent }」が完了しませんでした: { $outcome }

journal.cli.share.startup.failed = { $command }の実行に失敗しました: { $detail }

journal.cli.share.startup.runtime.current = ワーカー実行ファイルを解決できませんでした: { $error }

journal.cli.share.startup.runtime.parent = ワーカー実行ファイルに親ディレクトリがありません: { $path }

journal.cli.share.startup.runtime.root = 実行ファイルのディレクトリからインストールルートを解決できませんでした: { $path }

journal.cli.share.startup.sibling.missing = { $command }の実行に失敗しました: 同じ階層の実行ファイル{ $path }がありません

journal.cli.share.startup.sibling.parent = { $command }の実行に失敗しました: 現在の実行ファイルに親ディレクトリがありません

journal.cli.share.transport.child.inspect = 終了前に子プロセスを調べられませんでした: { $detail }

journal.cli.share.transport.child.reap = 子プロセスを回収できませんでした: { $detail }

journal.cli.share.transport.child.retry = 子プロセスの回収を再試行できませんでした: { $detail }

journal.cli.share.transport.child.terminate = 子プロセスを終了できませんでした: { $detail }

journal.cli.share.transport.collector = { $pipe }コレクター: { $detail }

journal.cli.share.transport.collector.panic = { $pipe }コレクター: スレッドでpanicが発生しました

journal.cli.share.transport.field.array = { $field }は配列またはnullである必要があります

journal.cli.share.transport.field.boolean = { $field }はブール値である必要があります

journal.cli.share.transport.field.optional = { $field }は文字列またはnullである必要があります

journal.cli.share.transport.field.string = { $field }は文字列である必要があります

journal.cli.share.transport.field.strings = { $field }は文字列のみを含む必要があります

journal.cli.share.transport.object = レコードは{ $json }オブジェクトである必要があります

journal.cli.share.transport.outcome = 応答の結果に対応していません

journal.cli.share.transport.pipe.missing = 通信用{ $pipe }が利用できません

journal.cli.share.transport.request.empty = { $contents }は空にできません

journal.cli.share.transport.request.overflow = { $overflow }では最初の内容パートがテキストである必要があります

journal.cli.share.transport.schema = レコードのスキーマに対応していません

journal.cli.share.transport.stdout.limit = { $stdout }が{ $limit }バイトで切り詰められました

journal.cli.share.transport.usage = { $usage }が必要です

journal.cli.share.transport.worker.channel = パイプワーカーの完了チャネル: { $detail }

journal.cli.share.transport.worker.join = { $pipe }ワーカーのjoin: スレッドでpanicが発生しました

journal.cli.share.transport.worker.start = { $pipe }ワーカーを起動できませんでした: { $detail }

journal.cli.share.transport.writer = { $stdin }ライター: { $detail }

journal.cli.share.transport.writer.panic = { $stdin }ライター: スレッドでpanicが発生しました

journal.cli.share.usage.match = usage: { $syntax }

journal.cli.share.usage.package = usage: { $syntax }

journal.cli.share.usage.root = usage: { $syntax }

journal.cli.streams.arguments = usage: { $syntax }{ $break }{ $command }: エラー: 認識できない引数: { $arguments }

journal.cli.streams.empty = ストリームが見つかりませんでした

journal.cli.streams.header.day = 最終日

journal.cli.streams.header.name = 名前

journal.cli.streams.header.segment = 最後の区間

journal.cli.streams.header.sequence = 連番

journal.cli.streams.header.type = 種類

journal.cli.streams.help = usage: { $syntax }{ $paragraph }ストリームのアイデンティティを確認および管理します{ $paragraph }位置引数:{ $break }{ $indent }{ $name_input }{ $name_space }確認するストリーム名 (省略するとすべてのストリームを一覧表示){ $paragraph }オプション:{ $break }{ $indent }{ $help_input }{ $help_space }このヘルプを表示して終了する{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }区間ごとのマーカーからストリームの状態を再構築する{ $break }{ $indent }{ $verbose_input }{ $verbose_space }詳細出力をオンにする{ $break }{ $indent }{ $debug_input }{ $debug_space }デバッグログをオンにする

journal.cli.streams.inspect.malformed = ストリーム{ $path }を読み取れませんでした: 形式が正しくないレコード

journal.cli.streams.inspect.not.found = ストリームが見つかりません: { $name }

journal.cli.streams.list.error = ストリームを一覧表示できませんでした: { $error }

journal.cli.streams.marker.sequence = 読み取れないマーカー{ $path }: 無効な連番

journal.cli.streams.marker.unreadable = 読み取れないマーカー{ $path }: マーカーを読み取れませんでした

journal.cli.streams.rebuild.empty = { $segment_quantity ->
   *[other] ストリームが見つかりませんでした ({ $segments }個の区間をスキャン)
}

journal.cli.streams.rebuild.result = { $stream_quantity ->
   *[other] { $segment_quantity ->
       *[other] { $segments }個の区間から{ $streams }件のストリームを再構築しました:
    }
}

journal.cli.streams.record.malformed = ストリームのレコード{ $path }を読み取れませんでした: 形式が正しくないレコード

journal.cli.streams.repair.ahead = { $stream }: ストリーム状態の連番がマーカーより進んでいます。変更しませんでした

journal.cli.streams.repair.locked = { $stream }: { $path }をロックできませんでした。変更しませんでした

journal.cli.streams.repair.malformed = { $stream }: { $path }に形式が正しくないストリームレコードがあります。変更しませんでした

journal.cli.streams.repair.missing = { $stream }: { $path }にストリームレコードがありません。変更しませんでした

journal.cli.streams.repair.write.failed = { $stream }: { $path }への書き込みに失敗しました: アトミックな反映に失敗しました

journal.cli.streams.segments.error = 区間を一覧表示できませんでした: { $error }

journal.cli.streams.supervisor = ジャーナルは実行中ではありません。「{ $command }」で起動して再試行してください。

journal.cli.talent.compose.facet.missing = 分野「{ $facet }」が見つかりません

journal.cli.talent.compose.prompt.path.has.no.parent = 処理モジュール{ $talent }: プロンプトのパスに親ディレクトリがありません

journal.cli.talent.compose.prompt.path.is.missing = 処理モジュール{ $talent }: プロンプトのパスがありません

journal.cli.talent.compose.schema.directory.is.unavailable = 処理モジュール{ $talent }: スキーマディレクトリが利用できません: { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = 処理モジュール{ $talent }: スキーマファイルを読み取れませんでした: { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = 処理モジュール{ $talent }: スキーマファイルが有効な{ $schema_format }ではありません: { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = 処理モジュール{ $talent }: スキーマファイルが有効な{ $json }ではありません: { $path }

journal.cli.talent.compose.schema.file.not.found.cause = 処理モジュール{ $talent }: スキーマファイルが見つかりません: { $error }

journal.cli.talent.compose.schema.file.not.found.path = 処理モジュール{ $talent }: スキーマファイルが見つかりません: { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = 処理モジュール{ $talent }: スキーマは文字列である必要がありますが、{ $type_name }を受け取りました: { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = 処理モジュール{ $talent }: スキーマパスが処理モジュールディレクトリの外に出ています: { $path }

journal.cli.talent.compose.schema.path.must.be.relative = 処理モジュール{ $talent }: スキーマパスは相対パスである必要があります: { $path }

journal.cli.talent.compose.schema.path.must.not.contain = 処理モジュール{ $talent }: スキーマパスに「..」を含めることはできません: { $path }

journal.cli.talent.compose.settings = ジャーナルの構成を読み取れませんでした: { $detail }

journal.cli.talent.config.access.retired = プロンプト「{ $talent }」は使われなくなった{ $access_tier }を設定しています

journal.cli.talent.config.activities = アクティビティでスケジュールされたプロンプト「{ $talent }」には、空でない{ $activities }リストが必要です (一致させるアクティビティの種類、またはすべての種類を示す{ $all_types })。

journal.cli.talent.config.budget.invalid = プロンプト「{ $talent }」の{ $max_output_tokens } { $value }が無効です。同梱モデルで測定した正の整数が想定されています。

journal.cli.talent.config.budget.required = プロンプト「{ $talent }」に必要な{ $max_output_tokens }がありません。同梱モデルで最大の出力を測定し、その1.5倍を256の倍数に切り上げた値を宣言してください。

journal.cli.talent.config.budget.retired = プロンプト「{ $talent }」は使われなくなった{ $thinking_budget }を宣言しています。思考は所有者自身のモデルについて、思考ページでのみ設定します。

journal.cli.talent.config.cwd.retired = プロンプト「{ $talent }」は使われなくなった{ $cwd }を設定しています

journal.cli.talent.config.frontmatter = { $path }のフロントマターを解析できませんでした

journal.cli.talent.config.output.required = プロンプト「{ $talent }」はtype={ $generate }ですが、必要な{ $output }フィールドがありません。

journal.cli.talent.config.priority = スケジュールされたプロンプト「{ $talent }」に必要な{ $priority }フィールドがありません。{ $schedule }を持つすべてのプロンプトで優先度を明示する必要があります。

journal.cli.talent.config.read = { $path }を読み取れませんでした: { $error }

journal.cli.talent.config.stat = { $path }の情報を取得できませんでした: { $error }

journal.cli.talent.config.stem = 処理モジュールのファイル名に{ $encoding }のベース名がありません: { $path }

journal.cli.talent.config.type.invalid = プロンプト「{ $talent }」のtype { $value }が無効です。{ $generate }が想定されています。

journal.cli.talent.config.type.required = プロンプト「{ $talent }」にはoutputがありますが、必要な{ $type }フィールドがありません。

journal.cli.talent.daily.accepted.response = 受け入れ済みの応答がありません

journal.cli.talent.daily.accepted.result = 受け入れ済みの日次結果がありません

journal.cli.talent.daily.artifact.before = 競合: プロンプトの準備後に必要な成果物が変更されました

journal.cli.talent.daily.artifact.changed = 競合: 準備後に必要な出力が変更されました

journal.cli.talent.daily.artifact.snapshot = 固定された必要成果物のスナップショットがありません

journal.cli.talent.daily.artifact.snapshot.invalid = 固定された成果物スナップショットが無効です: { $error }

journal.cli.talent.daily.attempt.day = 日次の試行の日付がありません

journal.cli.talent.daily.attempt.day.invalid = 日次の試行の日付が無効です

journal.cli.talent.daily.attempt.mismatch = 日次{ $key }が一致しません

journal.cli.talent.daily.attempt.token = 日次の試行のトークンがありません

journal.cli.talent.daily.commit.observer = エンティティの事実の状態が想定されています

journal.cli.talent.daily.commit.suggest = エンティティの提案の状態が想定されています

journal.cli.talent.daily.commit.text = テキスト出力が想定されています

journal.cli.talent.daily.facet.changed = 競合: プロンプトの準備後に所属先の分野が変更されました

journal.cli.talent.daily.facet.identity = 固定された分野のアイデンティティがありません

journal.cli.talent.daily.facet.path = 無効な分野出力パス

journal.cli.talent.daily.maintenance.changed = 競合: プロンプトの準備後に日次時刻が変更されました

journal.cli.talent.daily.maintenance.output = 無効なメンテナンス出力: { $error }

journal.cli.talent.daily.maintenance.primary = メンテナンス出力にprimaryがありません

journal.cli.talent.daily.maintenance.snapshot = 固定された日次時刻のスナップショットがありません

journal.cli.talent.daily.observer.changed = 競合: プロンプトの準備後に観測値が変更されました

journal.cli.talent.daily.observer.conflict = 競合: { $error }

journal.cli.talent.daily.observer.entity.gone = 競合: 観測値のエンティティがなくなりました

journal.cli.talent.daily.observer.validation = 検証: { $error }

journal.cli.talent.daily.output.outside = 日次出力がジャーナルの外にあります

journal.cli.talent.daily.output.path = 無効な日次出力パス

journal.cli.talent.daily.owner.alias.claimed = 競合: 準備後に、昇格対象の別名がほかで使われました

journal.cli.talent.daily.owner.alias.target.detached = 競合: 別名の対象は関連付けが外されています

journal.cli.talent.daily.owner.identity.blocked.facet = 競合: 昇格対象の名前がこの分野で非表示になっています

journal.cli.talent.daily.owner.identity.blocked.hidden = 競合: エンティティが非表示のため、名前は変更されませんでした

journal.cli.talent.daily.owner.identity.blocked.identity = 競合: 昇格対象のアイデンティティが非表示です

journal.cli.talent.daily.owner.identity.changed = 競合: 準備後に昇格対象のアイデンティティが変更されました

journal.cli.talent.daily.owner.identity.deleted = 競合: 準備後に昇格対象のアイデンティティが削除されました

journal.cli.talent.daily.owner.identity.disappeared = 競合: 昇格対象のアイデンティティがなくなりました

journal.cli.talent.daily.owner.identity.map.group.lost = 競合: 昇格対象{ $name }は{ $directory }に一致しますが、アイデンティティマップのグループが失われました

journal.cli.talent.daily.owner.identity.merged = 競合: 準備後に昇格対象のアイデンティティが統合されました

journal.cli.talent.daily.owner.identity.moved = 競合: 準備後に昇格対象のアイデンティティが移動されました

journal.cli.talent.daily.owner.identity.unreadable = 競合: 昇格対象{ $name }からエンティティID { $slug }が導出されますが、そのアイデンティティ{ $directory }を読み取れません

journal.cli.talent.daily.owner.merge.proposals.changed = 競合: 準備後に統合の候補が変更されました

journal.cli.talent.daily.owner.name.matches.multiple = 競合: 昇格対象{ $name }が名前で{ $count }件のアイデンティティに一致しました

journal.cli.talent.daily.owner.no.usable.entity.id = 競合: 昇格対象{ $name }に使用できるエンティティIDがありません

journal.cli.talent.daily.owner.owning.facet.changed.absent = 競合: 所属先の分野が存在しません

journal.cli.talent.daily.owner.owning.facet.changed.invalid = 競合: 所属先の分野に有効な固定IDがありません

journal.cli.talent.daily.owner.owning.facet.changed.replaced = 競合: 準備後に所属先の分野が置き換えられました

journal.cli.talent.daily.owner.principal.grant.refused.exists = 競合: ジャーナルの所有者はすでに存在するため、この人には印が付けられていません

journal.cli.talent.daily.owner.principal.grant.refused.name = 競合: 設定済みの所有者名がこの人と一致しなくなりました

journal.cli.talent.daily.owner.principal.settings = ジャーナルの設定を読み取れなかったため、この人は所有者として印が付けられませんでした

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = 競合: 昇格されたエンティティは非表示です

journal.cli.talent.daily.owner.promoted.entity.blocked.name = 競合: 昇格されたエンティティ{ $name }は非表示です

journal.cli.talent.daily.owner.relationship.changed = 競合: 準備後に昇格の関係が変更されました

journal.cli.talent.daily.owner.relationship.occupied = 競合: 昇格対象{ $name }に必要な関係ディレクトリ{ $relationship_dir }はすでに使われています

journal.cli.talent.daily.packet.absent = 日次の試行に固定されたパケットがありません

journal.cli.talent.daily.packet.digest = 日次パケットのハッシュが一致しません

journal.cli.talent.daily.packet.scope = 日次パケットの範囲が一致しません

journal.cli.talent.daily.packet.talent = 日次パケットの処理モジュールが一致しません

journal.cli.talent.daily.parse.entities = entitiesは配列である必要があります

journal.cli.talent.daily.parse.output = 出力をJSONとして解析できませんでした: { $error }

journal.cli.talent.daily.publication.plan = 反映には保持された生成結果と正確な準備済み計画が必要です

journal.cli.talent.daily.publication.record = 反映のレコードがありません

journal.cli.talent.daily.response.malformed = 保持された日次応答の形式が正しくありません

journal.cli.talent.daily.retry.scope = 日次の再試行範囲が変更されました

journal.cli.talent.daily.review.aliases = 確認の昇格候補にaliasesがありません

journal.cli.talent.daily.review.eligibility = 固定された確認の適格性がありません

journal.cli.talent.daily.review.hints = 固定された確認の手がかりがありません

journal.cli.talent.daily.review.inputs = 固定された確認の受け入れ入力がありません

journal.cli.talent.daily.review.merges = 確認出力にmergesがありません

journal.cli.talent.daily.review.name = 固定された候補に名前がありません

journal.cli.talent.daily.review.owner = 固定された確認の所有元の状態がありません

journal.cli.talent.daily.review.promotion = 固定された昇格の所有元の状態がありません

journal.cli.talent.daily.review.promotion.changed = 競合: 準備後に昇格の所有元の状態が変更されました

journal.cli.talent.daily.review.promotions = 確認出力にpromotionsがありません

journal.cli.talent.daily.review.proposals = 固定された提案の状態がありません

journal.cli.talent.daily.review.proposals.changed = 競合: 準備後に統合の候補が変更されました

journal.cli.talent.daily.review.type = 固定された候補に種類がありません

journal.cli.talent.daily.type = 対応していない処理モジュールの種類: { $kind }

journal.cli.talent.daily.validation.aliases = 検証: 昇格された確認候補にはaliases配列が必要です

journal.cli.talent.daily.validation.json = 検証: 無効な{ $shape } JSON: { $error }

journal.cli.talent.daily.validation.maintenance.missing = 検証: メンテナンスのprimaryがありません

journal.cli.talent.daily.validation.maintenance.time = 検証: メンテナンスのprimaryはHH:MM形式である必要があります

journal.cli.talent.daily.validation.merges = 検証: 確認のmergesは配列である必要があります

journal.cli.talent.daily.validation.observer = 検証: entities:entity_observerにはentities配列が必要です

journal.cli.talent.daily.validation.promotions = 検証: 確認のpromotionsは配列である必要があります

journal.cli.talent.daily.validation.suggest = 検証: suggest entitiesは配列である必要があります

journal.cli.talent.daily.write.contract = { $talent }の日次書き込みコントラクトに対応していません

journal.cli.talent.error.list.choice = usage: { $syntax }{ $line_break }{ $program }: エラー: 引数{ $flag }: 無効な選択肢: 「{ $value }」 ({ $choices }から選択)

journal.cli.talent.error.list.unknown = usage: { $syntax }{ $line_break }{ $program }: エラー: 認識できない引数: { $arguments }

journal.cli.talent.error.list.value = usage: { $syntax }{ $line_break }{ $program }: エラー: 引数{ $flag }: 引数が1つ必要です

journal.cli.talent.error.log.required = usage: { $syntax }{ $line_break }{ $program }: エラー: 次の引数が必要です: { $arguments }

journal.cli.talent.error.logs.count = usage: { $syntax }{ $line_break }{ $program }: エラー: 引数{ $count_options }: 無効な整数値: 「{ $value }」

journal.cli.talent.error.logs.value = usage: { $syntax }{ $line_break }{ $program }: エラー: 引数{ $flag }: 引数が1つ必要です

journal.cli.talent.error.passages.required = usage: { $syntax }{ $line_break }{ $program }: エラー: 次の引数が必要です: { $arguments }

journal.cli.talent.error.passages.unknown = usage: { $syntax }{ $line_break }{ $program }: エラー: 認識できない引数: { $arguments }

journal.cli.talent.error.passages.value = usage: { $syntax }{ $line_break }{ $program }: エラー: 引数{ $flag }: 引数が1つ必要です

journal.cli.talent.error.root.choice = usage: { $syntax }{ $line_break }{ $program }: エラー: 引数{ $subcommand }: 無効な選択肢: 「{ $value }」 ({ $choices }から選択)

journal.cli.talent.error.root.encoding = usage: { $syntax }{ $line_break }{ $program }: エラー: 引数が有効な{ $encoding }ではありません

journal.cli.talent.error.root.unknown = usage: { $syntax }{ $line_break }{ $program }: エラー: 認識できない引数: { $arguments }

journal.cli.talent.error.show.required = usage: { $syntax }{ $line_break }{ $program }: エラー: 次の引数が必要です: { $arguments }

journal.cli.talent.error.show.unknown = usage: { $syntax }{ $line_break }{ $program }: エラー: 認識できない引数: { $arguments }

journal.cli.talent.error.show.value = usage: { $syntax }{ $line_break }{ $program }: エラー: 引数{ $flag }: 引数が1つ必要です

journal.cli.talent.facet.malformed = { $path }に形式が正しくないデータがあります

journal.cli.talent.facet.malformed.line = { $path }の{ $line }行目に形式が正しくないデータがあります

journal.cli.talent.facet.object = 分野の宣言がオブジェクトではありません: { $path }

journal.cli.talent.floor.invalid.budget = { $budget }がないか無効です

journal.cli.talent.floor.mismatch = { $entries ->
   *[other] { $sources ->
       *[other] 項目の件数が一致しません: 解析した項目は{ $entries }件ですが、元データは{ $sources }件です
    }
}

journal.cli.talent.help.list = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }このヘルプを表示して終了する{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        スケジュール種別で絞り込む{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        由来で絞り込む{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }無効になっているプロンプトも含める{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl }として出力する

journal.cli.talent.help.log = usage: { $syntax }{ $line_break }{ $line_break }位置引数:{ $line_break }  { $id }エージェントID{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }このヘルプを表示して終了する{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }生の{ $jsonl }を出力する{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }イベントの詳細を展開する

journal.cli.talent.help.logs = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }位置引数:{ $line_break }  { $agent }指定したエージェントだけに絞り込む{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }このヘルプを表示して終了する{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        表示する実行の件数 (デフォルト: 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }この日の実行のみ表示する{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }日次スケジュールの実行のみ表示する{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }エラーの実行のみ表示する{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }グループ別の概要を表示する

journal.cli.talent.help.passages = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }アクティビティ処理モジュールが読むソースから一節をそのままコピーします。{ $line_break }短いソース単位はモデル呼び出しなしでそのまま残し、長い単位では{ $line_break }コピーする内容を選ぶために生成を1回行います。一節はジャーナルに{ $line_break }書き込まれません。生成の使用量はほかの処理と同じようにログに残ります。{ $line_break }{ $line_break }位置引数:{ $line_break }  { $name }アクティビティ処理モジュール名 (workやconversationなど){ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }このヘルプを表示して終了する{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $json }として一節のドキュメントを出力する{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }アクティビティの日付{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }アクティビティの分野{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }アクティビティID

journal.cli.talent.help.root = usage: { $syntax }{ $line_break }{ $line_break }処理モジュールのプロンプト構成を調べる{ $line_break }{ $line_break }位置引数:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }プロンプトをスケジュール別に一覧表示する{ $line_break }    { $show }指定したプロンプトの詳細を表示する{ $line_break }    { $passages }アクティビティのソースから一節をコピーする{ $line_break }    { $logs }最近の処理モジュールの実行ログを表示する{ $line_break }    { $log }エージェント実行のイベントを表示する{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }このヘルプを表示して終了する{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }詳細出力をオンにする{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }デバッグログをオンにする

journal.cli.talent.help.show = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }位置引数:{ $line_break }  { $name }プロンプト名{ $line_break }{ $line_break }オプション:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }このヘルプを表示して終了する{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl }として出力する{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }プロンプトのコンテキスト全体を表示する (予行モード){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }プロンプトのコンテキストの日付{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }区間スケジュールのプロンプトの区間{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }複数分野のプロンプトの分野{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }アクティビティスケジュールのプロンプトのアクティビティID{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }ツールエージェント用のサンプルクエリ{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }切り詰めずに内容全体を表示する

journal.cli.talent.hook.briefing.date.overflow = 朝のまとめの日付がオーバーフローしました

journal.cli.talent.hook.briefing.failed = 朝のまとめの事前フックの実行に失敗しました: { $error }

journal.cli.talent.hook.budget = 準備されたリクエストが下限の入力上限に収まりません

journal.cli.talent.hook.daily.lookback = 日次スケジュールの遡り範囲が{ $range }の範囲外です

journal.cli.talent.hook.day.invalid = 無効または解析できない日付: 「{ $day }」

journal.cli.talent.hook.day.missing = 日付がありません

journal.cli.talent.hook.document.stream = ドキュメントインポートの区間ではありません

journal.cli.talent.hook.entity.minimum = { $entity }のエンティティパケットが{ $count }文字以上あります。上限は{ $maximum }文字です

journal.cli.talent.hook.entity.name = エンティティ名がありません

journal.cli.talent.hook.entity.size = { $entity }のエンティティパケットが{ $count }文字あります。上限は{ $maximum }文字です

journal.cli.talent.hook.facet.missing = 分野がありません

journal.cli.talent.hook.facet.read = 分野{ $facet }を読み取れませんでした: { $error }

journal.cli.talent.hook.facets.list = 分野を一覧表示できませんでした: { $error }

journal.cli.talent.hook.facts.size = エンティティの事実コンテキストが{ $count }文字あります。上限は{ $maximum }文字です

journal.cli.talent.hook.failure = 処理モジュール「{ $talent }」の{ $phase }フック「{ $stage }」: { $detail }

journal.cli.talent.hook.identities.read = エンティティのアイデンティティを読み取れませんでした: { $error }

journal.cli.talent.hook.identity.object = エンティティのアイデンティティがオブジェクトではありません: { $path }

journal.cli.talent.hook.lookup.control = 無効なパス要素「{ $candidate }」: 名前に制御文字が含まれています

journal.cli.talent.hook.lookup.dotcomponent = 無効なパス要素「{ $candidate }」: { $dot }および{ $parent }は有効な名前ではありません

journal.cli.talent.hook.lookup.empty = 無効なパス要素「{ $candidate }」: 名前が空です

journal.cli.talent.hook.lookup.kind = { $path }はディレクトリではありません ({ $kind })

journal.cli.talent.hook.lookup.layout = 直接レイアウトにはストリーム「{ $default_stream }」が必要です (指定値: { $stream })

journal.cli.talent.hook.lookup.rootorprefix = 無効なパス要素「{ $candidate }」: 名前は1つの相対要素である必要があります

journal.cli.talent.hook.lookup.separator = 無効なパス要素「{ $candidate }」: 名前にパス区切り文字が含まれています

journal.cli.talent.hook.possible.no.prompt = この処理モジュールにはプロンプトがありません

journal.cli.talent.hook.resolution.absent = 解決済みのあいまいさ{ $ambiguity }が、この解決呼び出しに含まれないエンティティ{ $entity }を参照しています

journal.cli.talent.hook.resolution.hidden = 解決済みのあいまいさ{ $ambiguity }が、非表示のエンティティ{ $entity }を参照しています

journal.cli.talent.hook.review.changed = 準備中に確認用の入力が変更されました

journal.cli.talent.hook.stream.layout = 直接レイアウトにはストリーム「{ $default_stream }」が必要です (指定値: 「{ $stream }」)

journal.cli.talent.hook.suggest.size = エンティティ提案のコンテキストが{ $count }文字あります。上限は{ $maximum }文字です

journal.cli.talent.hook.suggestions.array = 提案JSONに{ $entities }配列がありません

journal.cli.talent.hook.suggestions.json = { $path }の無効な提案JSON: { $error }

journal.cli.talent.hook.suggestions.missing = 提案の成果物がありません: { $path }

journal.cli.talent.hook.sunday = 要求日{ $day }は日曜日ではありません

journal.cli.talent.hook.transcript.bytes = 文字起こしのバイト列が有効なUTF-8ではありません

journal.cli.talent.hook.transcript.read = 文字起こし{ $file }を読み取れませんでした: { $error }

journal.cli.talent.hook.transcript.utf8 = 文字起こし{ $file }がUTF-8ではありません: { $error }

journal.cli.talent.hook.week.arguments = think --weeklyには、--dayの日付を1つだけ指定してください。

journal.cli.talent.hook.week.changed = 週の最初の日が変わりました。週次タスクをもう一度実行する前に、設定で国を確認してください。

journal.cli.talent.hook.week.incomplete = { $end }で終わる週は、今日{ $today }より前に完了していません

journal.cli.talent.hook.week.repair = この週の修正はもう保留中ではありません。別の修正を依頼する前に、保存済みのページを確認してください。

journal.cli.talent.hook.week.start = { $day }は週の途中の日です。{ $start }を最初の日として使うか、設定で国を確認してください。

journal.cli.talent.hook.week.unreadable = ジャーナルは{ $day }の保存済みの週を確認できませんでした。もう一度試す前に、reflections/weeklyのファイルを確認してください。

journal.cli.talent.hook.week.wait = ジャーナルは{ $day }に始まる週を更新できませんでした。もう一度試す前に、保存済みのページと保留中の修正を確認してください。

journal.cli.talent.last.age = { $age }前

journal.cli.talent.last.age.duration = { $age }前 ({ $duration })

journal.cli.talent.list.empty = フィルターに一致するプロンプトが見つかりませんでした。

journal.cli.talent.list.group.activity = アクティビティ:

journal.cli.talent.list.group.cadence = 定期実行:

journal.cli.talent.list.group.daily = 日次:

journal.cli.talent.list.group.segment = 区間:

journal.cli.talent.list.group.unscheduled = 未スケジュール:

journal.cli.talent.list.group.weekly = 週次:

journal.cli.talent.list.header.last = 最終実行

journal.cli.talent.list.header.name = 名前

journal.cli.talent.list.header.tags = タグ

journal.cli.talent.list.header.title = タイトル

journal.cli.talent.list.tag.disabled = 無効

journal.cli.talent.list.tag.fail = 失敗

journal.cli.talent.list.visible = { $count ->
   *[other] プロンプト{ $count }件 (無効{ $hidden }件を非表示。{ $disabled_flag }で表示)
}

journal.cli.talent.log.event.thinking = 思考

journal.cli.talent.log.event.tool = ツール

journal.cli.talent.log.event.updated = 更新

journal.cli.talent.log.missing = 処理モジュールの実行が見つかりません: { $run }

journal.cli.talent.log.tokens = { $result } [入力{ $input }/出力{ $output }]

journal.cli.talent.logs.day.invalid = 無効な{ $day_flag }形式: { $day }。想定形式: { $day_format }。

journal.cli.talent.logs.total = 合計

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = 結果がJSONオブジェクトではありません

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entitiesがリストではありません

journal.cli.talent.outcome.observer.parse = 結果をJSONとして解析できませんでした

journal.cli.talent.outcome.review.arrays = 結果に想定された配列がありません

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = 無効なJSON

journal.cli.talent.passages.generate = ソースの一節の取得処理がgenerateに接続できませんでした: { $error }

journal.cli.talent.passages.generate.missing = ソースの一節の取得処理がgenerateに接続できませんでした: 同じ階層の実行ファイル{ $path }がありません

journal.cli.talent.passages.generate.parent = ソースの一節の取得処理がgenerateに接続できませんでした: 現在の実行ファイルに親ディレクトリがありません

journal.cli.talent.passages.incomplete = 一部のソース単位に一節がありません。各単位の結果を確認してください

journal.cli.talent.passages.unavailable = ソースの一節が利用できません: { $detail }

journal.cli.talent.passages.unit.failed = # 単位{ $index } · { $kind } · 一節なし: { $reason }

journal.cli.talent.passages.unit.failed.time = # 単位{ $index } · { $kind } · { $time } · 一節なし: { $reason }

journal.cli.talent.passages.unit.not.attempted = # 単位{ $index } · { $kind } · 未実行

journal.cli.talent.passages.unit.not.attempted.time = # 単位{ $index } · { $kind } · { $time } · 未実行

journal.cli.talent.passages.unit.passages = { $count ->
   *[other] # 単位{ $index } · { $kind } · 一節{ $count }件
}

journal.cli.talent.passages.unit.passages.time = { $count ->
   *[other] # 単位{ $index } · { $kind } · { $time } · 一節{ $count }件
}

journal.cli.talent.passages.verbatim = ソースからの抜粋 (原文):

journal.cli.talent.path.absolute = ジャーナルのパスは相対パスである必要があります

journal.cli.talent.path.backslash = ジャーナルのパスにはスラッシュ (/)を使ってください

journal.cli.talent.path.component = ジャーナルのパスに無効な要素が含まれています

journal.cli.talent.path.day = 日付は{ $day_format }形式である必要があります

journal.cli.talent.path.empty = ジャーナルのパスは空にできません

journal.cli.talent.path.escape = { $relative }がジャーナルのルートの外に出ています (解決先: { $path })

journal.cli.talent.path.unreadable = ジャーナルのパスを読み取れません

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = 構成「{ $name }」で無効な{ $timeout }が宣言されています

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = 無効な構成: { $type }、{ $day }、または{ $prompt }が必要です

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = 無効な構成: { $segment }または{ $span }には{ $day }が必要です

journal.cli.talent.prepare.invalid.talent.type.kind = 無効な処理モジュールの種類「{ $kind }」

journal.cli.talent.prepare.memory.incomplete = 非公開の記憶コンテキストが不完全です

journal.cli.talent.prepare.request.field.field.is.retired = リクエストフィールド「{ $field }」は使われなくなりました

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = 処理モジュール「{ $name }」のリクエストによる「{ $field }」の上書きは許可されていません ({ $declared } != { $requested })

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = 「{ $field }」のリクエストによる上書きは許可されていません。思考のプロバイダーとモデルは思考ページでのみ設定します

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = 「{ $field }」のリクエストによる上書きは許可されていません。処理モジュールの上限はそれぞれ固有のものです

journal.cli.talent.prepare.segment.missing = { $count ->
   *[other] 区間ディレクトリが見つかりません: { $segments }
}

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = 処理モジュール「{ $name }」がフロントマターで「{ $field }」を宣言しています。思考のプロバイダーとモデルは思考ページでのみ設定します

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = 処理モジュール「{ $name }」がフロントマターで{ $outbound_approval }を宣言しています。このフィールドは起動構成でのみ指定でき、処理モジュールの定義には指定できません

journal.cli.talent.prepare.talent.name.not.found = 処理モジュール「{ $name }」が見つかりません

journal.cli.talent.prepare.talent.request.missing.name = 処理モジュールのリクエストに名前がありません

journal.cli.talent.preview.all.lines = (全{ $count }行を見るには{ $full_flag }を使ってください)

journal.cli.talent.preview.banner = この処理モジュールが送信する内容のプレビューです。実際の実行と同じ組み立てを行いますが、モデルは呼び出されません。

journal.cli.talent.preview.effective = 適用されるプロンプト: { $talent }

journal.cli.talent.preview.empty = (空)

journal.cli.talent.preview.instruction = 指示

journal.cli.talent.preview.no.day = 日付が指定されていないため、このプレビューにはその日の区間が含まれません。含めるには{ $day_flag } { $day_format }を指定してください。

journal.cli.talent.preview.omitted = { $count ->
   *[other] ... ({ $count }行省略)
}

journal.cli.talent.preview.omitted.legacy = ... ({ $count }行省略)

journal.cli.talent.preview.prestep = プロンプトのプレビューではこの処理モジュールを組み立てられません: 必要な事前の手順が利用できません。

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = 予定やcogitateの項目ではなく、完了した所有者のアクティビティを選んでください。

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = このアクティビティの種類向けに構成された処理モジュールを選んでください。

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = アクティビティのソースを読み込む処理モジュールを選んでください。

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = 事前の手順なしでアクティビティのソースを読む処理モジュールを選んでください。

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = ネイティブランタイムで必要な事前の手順が利用できる処理モジュールを選んでください。

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = 次のスケジュールの処理モジュールを選んでください: { $schedule }

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = 要求した日付と分野に保存されているアクティビティIDを選んでください。

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = 1個以上の区間を持つアクティビティを選んでください。

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = { $activity_flag }または{ $segment_flag }のいずれかを選んでください (両方は不可)。

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = アクティビティのプレビュー入力を修正してから再試行してください: { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = 処理モジュールの構成を修正してください: { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = 選択したアクティビティと処理モジュールが対象になるようにしてから、再試行してください。

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = 選択した処理モジュールが対象になるようにしてから再試行してください。

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = { $day_flag } { $yyyymmdd }、{ $facet_flag } { $name }、および{ $activity_flag } IDを指定してください。

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = { $day_flag } { $yyyymmdd }を{ $activity_flag }とともに指定してください。

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = { $facet_flag } { $name }を{ $activity_flag }とともに指定してください。

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = 要求した日付と分野にあるこのIDの重複項目を削除してください。

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = アクティビティの期間を修復し、すべての区間が空でない文字列になるようにしてください。

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = 読み取り可能なアクティビティの項目ファイルを復元してから再試行してください: { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = 読み取り可能な区間ディレクトリを復元してから再試行してください: { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = 読み取り可能な区間ディレクトリを復元してから再試行してください: { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = 選択したアクティビティの区間を復元してから、再試行してください。

journal.cli.talent.preview.skipped = この処理モジュールは実行されません: { $reason }

journal.cli.talent.show.body = 本文:

journal.cli.talent.show.body.lines = { $count ->
   *[other] { $count }行
}

journal.cli.talent.show.hook = プロンプト「{ $talent }」はフックプロンプトのため、直接実行できません。

journal.cli.talent.show.missing = プロンプトが見つかりません: { $talent }

journal.cli.talent.show.missing.path = プロンプトが見つかりません: { $talent }{ $line_break }  確認した場所: { $path }

journal.cli.talent.show.variables = 変数:

journal.cli.talent.startup.executable = 処理モジュールの実行に失敗しました: 現在の実行ファイルを調べられませんでした: { $error }

journal.cli.talent.startup.package = 処理モジュールの実行に失敗しました: インストール済みの{ $package }パッケージが見つかりませんでした

journal.cli.talent.work.duration = 無効なWorkソースの期間: { $error }

journal.cli.talent.work.duration.range = Workソースの期間が範囲外です

journal.cli.talent.work.interval = 無効なWorkソースの間隔: { $error }

journal.cli.talent.work.interval.range = Workソースの間隔が範囲外です

journal.cli.talent.work.key = 無効なWorkソースの区間: { $segment }

journal.cli.talent.work.read = Work区間の結果を読み取れませんでした: { $error }

journal.cli.talent.work.unavailable = Workソースの区間が利用できません: { $day }/{ $segment }

journal.cli.host.experiences.list.facet.failed = 分野{ $facet }の体験を一覧表示できませんでした: { $error }

journal.cli.host.experiences.list.facets.failed = 分野を一覧表示できませんでした: { $error }

journal.cli.host.experiences.list.failed = 体験を一覧表示できませんでした: { $error }
