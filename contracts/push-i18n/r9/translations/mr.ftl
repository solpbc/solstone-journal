push.proof.count = { $count ->
    [one] { $count } आयटम तयार आहे.
   *[other] { $count } आयटम तयार आहेत.
}

push.proof.new = नवीन चाचणी मेसेज तयार आहे.

push.proof.state = { $state ->
    [ready] चाचणीसाठी तयार.
   *[waiting] चाचणीची वाट पाहत आहे.
}

push.test.body = तुमच्या जर्नलकडून चाचणी नोटिफिकेशन.

push.test.title = solstone
