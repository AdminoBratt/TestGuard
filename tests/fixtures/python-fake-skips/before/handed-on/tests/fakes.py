def refuse(cents):
    return cents


def gateway_with(mock):
    gateway = mock.Mock()
    gateway.send.side_effect = refuse
    return gateway
