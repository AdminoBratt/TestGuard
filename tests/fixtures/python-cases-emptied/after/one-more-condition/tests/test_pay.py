import pytest
from pay import total
from tests.cases import cases


@pytest.mark.parametrize('want', cases('total'))
def test_total(want):
    assert total() == want
