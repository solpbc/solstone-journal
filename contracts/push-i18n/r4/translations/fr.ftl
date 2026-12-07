push.proof.count = { $count ->
    [one] { $count } élément est prêt.
    [many] { $count } d’éléments sont prêts.
   *[other] { $count } éléments sont prêts.
    }

push.proof.new = un nouveau message de test est prêt.

push.proof.state = { $state ->
    [ready] prêt pour le test.
   *[waiting] en attente du test.
    }

push.test.body = notification de test de ton journal.

push.test.title = solstone
