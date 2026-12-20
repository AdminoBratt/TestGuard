import numpy as np
import matplotlib.pyplot as plt
import matplotlib as mpl
from matplotlib.testing.decorators import image_comparison
import pytest

def test_boundarynorm_cursor_data():
    """Test that cursor data formatting works with BoundaryNorm."""
    fig, ax = plt.subplots()
    norm = mpl.colors.BoundaryNorm(np.linspace(-4, 4, 5), 256)
    X = np.random.randn(10, 10)
    pc = ax.imshow(X, cmap='RdBu_r', norm=norm)
    
    # Test that format_cursor_data doesn't raise an exception
    data = X[0, 0]
    result = pc.format_cursor_data(data)
    assert isinstance(result, str)
    
    # Test with array data
    data = X[0:2, 0]
    result = pc.format_cursor_data(data)
    assert isinstance(result, str)
    
    plt.close(fig)
