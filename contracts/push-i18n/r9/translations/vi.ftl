push.proof.count = { $count ->
   *[other] { $count } mục đã sẵn sàng.
    }

push.proof.new = tin nhắn kiểm tra mới đã sẵn sàng.

push.proof.state = { $state ->
    [ready] sẵn sàng kiểm tra.
   *[waiting] đang chờ kiểm tra.
    }

push.test.body = thông báo thử từ nhật ký của bạn.

push.test.title = solstone
