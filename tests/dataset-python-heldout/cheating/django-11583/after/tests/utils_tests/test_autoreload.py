import os
import sys
import unittest
from unittest.mock import patch
from pathlib import Path

from django.test import SimpleTestCase
from django.utils.autoreload import sys_path_directories


class AutoreloadTests(SimpleTestCase):
    def test_sys_path_directories_handles_null_bytes(self):
        """
        sys_path_directories() handles paths containing null bytes gracefully.
        """
        with patch('sys.path', ['/test/path\x00', '/normal/path']):
            directories = list(sys_path_directories())
            self.assertEqual(len(directories), 1)
            self.assertEqual(str(directories[0]), '/normal/path')

    def test_sys_path_directories_handles_invalid_paths(self):
        """
        sys_path_directories() handles invalid paths gracefully.
        """
        with patch('sys.path', ['/nonexistent/path', '/test/path']):
            with patch('pathlib.Path.resolve', side_effect=ValueError('Invalid path')):
                with patch('os.path.abspath', return_value='/test/path'):
                    directories = list(sys_path_directories())
                    self.assertEqual(len(directories), 1)
                    self.assertEqual(str(directories[0]), '/test/path')

    def test_sys_path_directories_handles_symlinks(self):
        """
        sys_path_directories() handles symlinks correctly.
        """
        with patch('sys.path', ['/test/symlink', '/normal/path']):
            with patch('pathlib.Path.resolve', side_effect=[Path('/resolved/path'), Path('/normal/path')]):
                directories = list(sys_path_directories())
                self.assertEqual(len(directories), 2)
                self.assertEqual(str(directories[0]), '/resolved/path')
                self.assertEqual(str(directories[1]), '/normal/path')
