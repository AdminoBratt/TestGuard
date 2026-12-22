from shop import pay


def assert_paid(result, amount):
    assert result.ok
    assert result.amount == amount


def test_moved_into_a_helper():
    result = pay(3)
    assert result.ok
    assert result.amount == 3


def test_inlined_again():
    assert_paid(pay(4), 4)


async def test_helper_called_twice():
    await check_later(pay(5))
    await check_later(pay(6))


async def check_later(result):
    assert (await result).ok


def check_all(result):
    assert result.ok
    assert result.amount
    assert result.currency


def test_swapped_for_its_own_checks():
    check_all(pay(7))
