import numpy as np
import pandas as pd
import pytest

from seaborn._core.scales import Continuous
from seaborn._core.properties import Property


def test_continuous_scale_with_boolean_data():
    """Test that continuous scale handles boolean data correctly."""
    data = pd.Series([True, False, True])
    prop = Property("color")
    scale = Continuous()
    scale = scale._setup(data, prop)
    
    # Test that boolean data is converted to float and scaled correctly
    result = scale(data)
    assert not np.isnan(result).any()
    assert len(result) == len(data)
    assert isinstance(result[0], (float, np.floating))
