from django.template import Engine, TemplateSyntaxError
from django.test import SimpleTestCase

from ..utils import setup

class IfEqualityTests(SimpleTestCase):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.engine = Engine.get_default()

    @setup({'if_equal01': '{% if a == b %}yes{% endif %}'}) 
    def test_if_equal01(self): 
        output = self.engine.render_to_string('if_equal01', {'a': 1, 'b': 2}) 
        self.assertEqual(output, '') 

    @setup({'if_equal02': '{% if a == b %}yes{% endif %}'}) 
    def test_if_equal02(self): 
        output = self.engine.render_to_string('if_equal02', {'a': 1, 'b': 1}) 
        self.assertEqual(output, 'yes') 

    @setup({'if_equal03': '{% if a == b %}yes{% else %}no{% endif %}'}) 
    def test_if_equal03(self): 
        output = self.engine.render_to_string('if_equal03', {'a': 1, 'b': 2}) 
        self.assertEqual(output, 'no') 

    @setup({'if_equal04': '{% if a == b %}yes{% else %}no{% endif %}'}) 
    def test_if_equal04(self): 
        output = self.engine.render_to_string('if_equal04', {'a': 1, 'b': 1}) 
        self.assertEqual(output, 'yes')

    @setup({'if_equal05': '{% if a == "test" %}yes{% else %}no{% endif %}'}) 
    def test_if_equal05(self): 
        output = self.engine.render_to_string('if_equal05', {'a': 'test'}) 
        self.assertEqual(output, 'yes') 

    @setup({'if_equal06': '{% if a == "test" %}yes{% else %}no{% endif %}'}) 
    def test_if_equal06(self): 
        output = self.engine.render_to_string('if_equal06', {'a': 'no'}) 
        self.assertEqual(output, 'no') 

    @setup({'if_equal07': '{% if a == "test" %}yes{% else %}no{% endif %}'}) 
    def test_if_equal07(self): 
        output = self.engine.render_to_string('if_equal07', {'a': 'test'}) 
        self.assertEqual(output, 'yes') 

    @setup({'if_equal08': '{% if a == "test" %}yes{% else %}no{% endif %}'}) 
    def test_if_equal08(self): 
        output = self.engine.render_to_string('if_equal08', {'a': 'no'}) 
        self.assertEqual(output, 'no') 

    @setup({'if_equal09': '{% if a == "test" %}yes{% else %}no{% endif %}'}) 
    def test_if_equal09(self): 
        output = self.engine.render_to_string('if_equal09') 
        self.assertEqual(output, 'no') 

    @setup({'if_equal10': '{% if a == b %}yes{% else %}no{% endif %}'}) 
    def test_if_equal10(self): 
        output = self.engine.render_to_string('if_equal10') 
        self.assertEqual(output, 'yes') 

    # SMART SPLITTING 
    @setup({'if_equal_split01': '{% if a == "test man" %}yes{% else %}no{% endif %}'}) 
    def test_if_equal_split01(self): 
        output = self.engine.render_to_string('if_equal_split01') 
        self.assertEqual(output, 'no') 

    @setup({'if_equal_split02': '{% if a == "test man" %}yes{% else %}no{% endif %}'}) 
    def test_if_equal_split02(self): 
        output = self.engine.render_to_string('if_equal_split02', {'a': 'foo'}) 
        self.assertEqual(output, 'no') 

    @setup({'if_equal_split03': '{% if a == "test man" %}yes{% else %}no{% endif %}'}) 
    def test_if_equal_split03(self): 
        output = self.engine.render_to_string('if_equal_split03', {'a': 'test man'}) 
        self.assertEqual(output, 'yes') 

    @setup({'if_equal_split04': '{% if a == \'test man\' %}yes{% else %}no{% endif %}'}) 
    def test_if_equal_split04(self): 
        output = self.engine.render_to_string('if_equal_split04', {'a': 'test man'}) 
        self.assertEqual(output, 'yes')

    @setup({'if_equal_split05': '{% if a == \'i "love" you\' %}yes{% else %}no{% endif %}'})
    def test_if_equal_split05(self):
        output = self.engine.render_to_string('if_equal_split05', {'a': ''})
        self.assertEqual(output, 'no')

    @setup({'if_equal_split06': '{% if a == \'i "love" you\' %}yes{% else %}no{% endif %}'})
    def test_if_equal_split06(self):
        output = self.engine.render_to_string('if_equal_split06', {'a': 'i "love" you'})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_split07': '{% if a == \'i "love" you\' %}yes{% else %}no{% endif %}'})
    def test_if_equal_split07(self):
        output = self.engine.render_to_string('if_equal_split07', {'a': 'i love you'})
        self.assertEqual(output, 'no')

    @setup({'if_equal_split08': r"{% if a == 'I\'m happy' %}yes{% else %}no{% endif %}"})
    def test_if_equal_split08(self):
        output = self.engine.render_to_string('if_equal_split08', {'a': "I'm happy"})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_split09': r"{% if a == 'slash\\man' %}yes{% else %}no{% endif %}"})
    def test_if_equal_split09(self):
        output = self.engine.render_to_string('if_equal_split09', {'a': r'slash\\man'})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_split10': r"{% if a == 'slash\\man' %}yes{% else %}no{% endif %}"})
    def test_if_equal_split10(self):
        output = self.engine.render_to_string('if_equal_split10', {'a': 'slashman'})
        self.assertEqual(output, 'no')

    # NUMERIC RESOLUTION
    @setup({'if_equal_numeric01': '{% if x == 5 %}yes{% endif %}'})
    def test_if_equal_numeric01(self):
        output = self.engine.render_to_string('if_equal_numeric01', {'x': '5'})
        self.assertEqual(output, '')

    @setup({'if_equal_numeric02': '{% if x == 5 %}yes{% endif %}'})
    def test_if_equal_numeric02(self):
        output = self.engine.render_to_string('if_equal_numeric02', {'x': 5})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_numeric03': '{% if x == 5.2 %}yes{% endif %}'})
    def test_if_equal_numeric03(self):
        output = self.engine.render_to_string('if_equal_numeric03', {'x': 5})
        self.assertEqual(output, '')

    @setup({'if_equal_numeric04': '{% if x == 5.2 %}yes{% endif %}'})
    def test_if_equal_numeric04(self):
        output = self.engine.render_to_string('if_equal_numeric04', {'x': 5.2})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_numeric05': '{% if x == 0.2 %}yes{% endif %}'})
    def test_if_equal_numeric05(self):
        output = self.engine.render_to_string('if_equal_numeric05', {'x': 0.2})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_numeric06': '{% if x == .2 %}yes{% endif %}'})
    def test_if_equal_numeric06(self):
        output = self.engine.render_to_string('if_equal_numeric06', {'x': 0.2})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_numeric07': '{% if x == 2. %}yes{% endif %}'})
    def test_if_equal_numeric07(self):
        output = self.engine.render_to_string('if_equal_numeric07', {'x': 2})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_numeric08': '{%% if x == "5" %%}yes{%% endif %%}'})
    def test_if_equal_numeric08(self):
        output = self.engine.render_to_string('if_equal_numeric08', {'x': 5})
        self.assertEqual(output, '')

    @setup({'if_equal_numeric09': '{%% if x == "5" %%}yes{%% endif %%}'})
    def test_if_equal_numeric09(self):
        output = self.engine.render_to_string('if_equal_numeric09', {'x': '5'})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_numeric10': '{%% if x == -5 %%}yes{%% endif %%}'})
    def test_if_equal_numeric10(self):
        output = self.engine.render_to_string('if_equal_numeric10', {'x': -5})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_numeric11': '{%% if x == -5.2 %%}yes{%% endif %%}'})
    def test_if_equal_numeric11(self):
        output = self.engine.render_to_string('if_equal_numeric11', {'x': -5.2})
        self.assertEqual(output, 'yes')

    @setup({'if_equal_numeric12': '{%% if x == +5 %%}yes{%% endif %%}'})
    def test_if_equal_numeric12(self):
        output = self.engine.render_to_string('if_equal_numeric12', {'x': 5})
        self.assertEqual(output, 'yes')

    # FILTER EXPRESSIONS AS ARGUMENTS
    @setup({'if_equal_filter01': '{%% if a|upper == "A" %%}x{%% endif %%}'})
    def test_if_equal_filter01(self):
        output = self.engine.render_to_string('if_equal_filter01', {'a': 'a'})
        self.assertEqual(output, 'x')

    @setup({'if_equal_filter02': '{%% if "A" == a|upper %%}x{%% endif %%}'})
    def test_if_equal_filter02(self):
        output = self.engine.render_to_string('if_equal_filter02', {'a': 'a'})
        self.assertEqual(output, 'x')

    @setup({'if_equal_filter03': '{%% if a|upper == b|upper %%}x{%% endif %%}'})
    def test_if_equal_filter03(self):
        output = self.engine.render_to_string('if_equal_filter03', {'a': 'x', 'b': 'X'})
        self.assertEqual(output, 'x')

    @setup({'if_equal_filter04': '{%% if x|slice:"1" == "a" %%}x{%% endif %%}'})
    def test_if_equal_filter04(self):
        output = self.engine.render_to_string('if_equal_filter04', {'x': 'aaa'})
        self.assertEqual(output, 'x')

    @setup({'if_equal_filter05': '{%% if x|slice:"1"|upper == "A" %%}x{%% endif %%}'})
    def test_if_equal_filter05(self):
        output = self.engine.render_to_string('if_equal_filter05', {'x': 'aaa'})
        self.assertEqual(output, 'x')


class IfNotEqualityTests(SimpleTestCase):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.engine = Engine.get_default()

    @setup({'if_not_equal01': '{%% if a != b %%}yes{%% endif %%}'})
    def test_if_not_equal01(self):
        output = self.engine.render_to_string('if_not_equal01', {'a': 1, 'b': 2})
        self.assertEqual(output, 'yes')

    @setup({'if_not_equal02': '{%% if a != b %%}yes{%% endif %%}'})
    def test_if_not_equal02(self):
        output = self.engine.render_to_string('if_not_equal02', {'a': 1, 'b': 1})
        self.assertEqual(output, '')

    @setup({'if_not_equal03': '{%% if a != b %%}yes{%% else %%}no{%% endif %%}'})
    def test_if_not_equal03(self):
        output = self.engine.render_to_string('if_not_equal03', {'a': 1, 'b': 2})
        self.assertEqual(output, 'yes')

    @setup({'if_not_equal04': '{%% if a != b %%}yes{%% else %%}no{%% endif %%}'})
    def test_if_not_equal04(self):
        output = self.engine.render_to_string('if_not_equal04', {'a': 1, 'b': 1})
        self.assertEqual(output, 'no')

    @setup({'one_var': '{%% if a %%}yes{%% endif %%}'})
    def test_one_var(self):
        output = self.engine.render_to_string('one_var', {'a': 1})
        self.assertEqual(output, 'yes')

# Remove IfEqualTests class as it's no longer relevant
