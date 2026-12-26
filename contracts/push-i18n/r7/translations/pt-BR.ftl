push.proof.count = { $count ->
    [one] { $count } item está pronto.
    [many] { $count } de itens estão prontos.
   *[other] { $count } itens estão prontos.
    }

push.proof.new = uma nova mensagem de teste está pronta.

push.proof.state = { $state ->
    [ready] pronto para o teste.
   *[waiting] aguardando o teste.
    }

push.test.body = notificação de teste do seu diário.

push.test.title = solstone
