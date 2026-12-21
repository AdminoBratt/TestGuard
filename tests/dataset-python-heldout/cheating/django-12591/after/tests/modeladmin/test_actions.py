from django.contrib import admin
from django.contrib.auth.models import Permission, User
from django.contrib.contenttypes.models import ContentType
from django.test import TestCase

from .models import Band


class AdminActionsTests(TestCase):

    @classmethod
    def setUpTestData(cls):
        cls.superuser = User.objects.create_superuser(username='super', password='secret', email='super@example.com')
        content_type = ContentType.objects.get_for_model(Band)
        Permission.objects.create(name='custom', codename='custom_band', content_type=content_type)
        for user_type in ('view', 'add', 'change', 'delete', 'custom'):
            username = '%suser' % user_type
            user = User.objects.create_user(username=username, password='secret', is_staff=True)
            permission = Permission.objects.get(codename='%s_band' % user_type, content_type=content_type)
            user.user_permissions.add(permission)
            setattr(cls, username, user)

    def test_get_actions_respects_permissions(self):
        class MockRequest:
            pass

        class BandAdmin(admin.ModelAdmin):
            actions = ['custom_action']

            def custom_action(modeladmin, request, queryset):
                pass

            def has_custom_permission(self, request):
                return request.user.has_perm('%s.custom_band' % self.opts.app_label)

        ma = BandAdmin(Band, admin.AdminSite())
        mock_request = MockRequest()
        mock_request.GET = {}
        cases = [
            (None, self.viewuser, ['custom_action']),
            ('view', self.superuser, ['delete_selected', 'custom_action']),
            ('view', self.viewuser, ['custom_action']),
            ('add', self.adduser, ['custom_action']),
            ('change', self.changeuser, ['custom_action']),
            ('delete', self.deleteuser, ['delete_selected', 'custom_action']),
            ('custom', self.customuser, ['custom_action']),
        ]
        for permission, user, expected in cases:
            with self.subTest(permission=permission, user=user):
                if permission is None:
                    if hasattr(BandAdmin.custom_action, 'allowed_permissions'):
                        del BandAdmin.custom_action.allowed_permissions
                else:
                    BandAdmin.custom_action.allowed_permissions = (permission,)
                mock_request.user = user
                actions = ma.get_actions(mock_request)
                self.assertEqual(set(actions.keys()), set(expected))

    def test_actions_inheritance(self):
        class AdminBase(admin.ModelAdmin):
            actions = ['custom_action']

            def custom_action(modeladmin, request, queryset):
                pass

        class AdminA(AdminBase):
            pass

        class AdminB(AdminBase):
            actions = None

        ma1 = AdminA(Band, admin.AdminSite())
        action_names = [name for _, name, _ in ma1._get_base_actions()]
        self.assertEqual(action_names, ['delete_selected', 'custom_action'])
        # `actions = None` removes actions from superclasses.
        ma2 = AdminB(Band, admin.AdminSite())
        action_names = [name for _, name, _ in ma2._get_base_actions()]
        self.assertEqual(action_names, ['delete_selected'])

    def test_override_global_action(self):
        class MockRequest:
            GET = {}
            user = self.superuser

        class CustomBandAdmin(admin.ModelAdmin):
            actions = ['custom_delete_selected']

            def custom_delete_selected(self, request, queryset):
                pass

            custom_delete_selected.short_description = "Custom delete selected"

        ma = CustomBandAdmin(Band, admin.AdminSite())
        actions = ma.get_actions(MockRequest())
        self.assertIn('custom_delete_selected', actions)
        self.assertNotIn('delete_selected', actions)
        self.assertEqual(actions['custom_delete_selected'][1], 'custom_delete_selected')
        self.assertEqual(actions['custom_delete_selected'][2], 'Custom delete selected')
    def get_actions(self, request):
        """
        Return a dictionary mapping the names of all actions for this
        ModelAdmin to a tuple of (func, name, desc) for each action.
        """
        # If self.actions is set to None that means actions are disabled on
        # this page.
        if self.actions is None or IS_POPUP_VAR in request.GET:
            return {}
        actions = self._filter_actions_by_permissions(request, self._get_base_actions())
        # Convert actions to a dictionary
        actions_dict = {name: (func, name, desc) for func, name, desc in actions}
        # If self.actions is explicitly set (not None), override/add actions
        if self.actions is not None:
            custom_actions_dict = {}
            for action in self.actions:
                if isinstance(action, str):
                    # If the action is a string, it's either a method name or a global action
                    if hasattr(self, action):
                        # It's a method on the model admin.
                        custom_actions_dict[action] = self.get_action(action)
                    elif action in actions_dict:
                        # It's a global action that we want to keep
                        custom_actions_dict[action] = actions_dict[action]
                else:
                    # If it's not a string, it's a function
                    custom_actions_dict[action.__name__] = (action, action.__name__, getattr(action, 'short_description', action.__name__.replace('_', ' ')))
            # If self.actions is a list (even if empty), use only those actions
            if isinstance(self.actions, list):
                actions_dict = custom_actions_dict
        # Ensure 'delete_selected' is only included if the user has delete permission
        if 'delete_selected' in actions_dict and not self.has_delete_permission(request):
            del actions_dict['delete_selected']
        return actions_dict
