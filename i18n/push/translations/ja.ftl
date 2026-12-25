push.proof.count = { $count ->
   *[other] { $count }件の項目が準備できました。
}

push.proof.new = 新しいテストメッセージが届きました。

push.proof.state = { $state ->
    [ready] テストの準備ができました。
   *[waiting] テストを待っています。
}

push.test.body = ジャーナルからのテスト通知です。

push.test.title = solstone
