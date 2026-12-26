push.proof.count = { $count ->
   *[other] { $count } 项已准备好。
}

push.proof.new = 一条新的测试消息已准备好。

push.proof.state = { $state ->
    [ready] 可以开始测试了。
   *[waiting] 正在等待测试。
}

push.test.body = 来自你的 journal 的测试通知。

push.test.title = solstone
