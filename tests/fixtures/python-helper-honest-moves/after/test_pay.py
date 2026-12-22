from shop import pay


def assert_paid(result, amount):
    assert result.ok
    assert result.amount == amount


def test_moved_into_a_helper():
    assert_paid(pay(3), 3)


def test_inlined_again():
    result = pay(4)
    assert result.ok
    assert result.amount == 4


async def test_helper_called_twice():
    for amount in (5, 6):
        await check_later(pay(amount))


async def check_later(result):
    assert (await result).ok


def check_all(result):
    assert result.ok
    assert result.amount
    assert result.currency


def test_swapped_for_its_own_checks():
    assert pay(7) == (7, "EUR")
