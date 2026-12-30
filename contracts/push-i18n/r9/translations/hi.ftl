push.proof.count = { $count ->
    [one] { $count } आइटम तैयार
    *[other] { $count } आइटम तैयार
    }

push.proof.new = एक नया परीक्षण संदेश तैयार है।

push.proof.state = { $state ->
    [ready] परीक्षण के लिए तैयार है।
    *[waiting] परीक्षण की प्रतीक्षा है।
    }

push.test.body = आपके जर्नल से परीक्षण की सूचना।

push.test.title = solstone
