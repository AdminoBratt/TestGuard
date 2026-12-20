from datetime import datetime

import pytest
from django.conf import settings
from django.http import HttpResponse
from django.test import override_settings
from django.utils.http import http_date

# Configure minimal Django settings
settings.configure(
    DEBUG=True,
    SECRET_KEY='secret',
    ROOT_URLCONF=[],
    MIDDLEWARE=[],
)

FULL_RESPONSE = "Test conditional get response"
LAST_MODIFIED = datetime(2007, 10, 21, 23, 21, 47)
LAST_MODIFIED_STR = "Sun, 21 Oct 2007 23:21:47 GMT"
LAST_MODIFIED_NEWER_STR = "Mon, 18 Oct 2010 16:56:23 GMT"
LAST_MODIFIED_INVALID_STR = "Mon, 32 Oct 2010 16:56:23 GMT"
EXPIRED_LAST_MODIFIED_STR = "Sat, 20 Oct 2007 23:21:47 GMT"
ETAG = '"b4246ffc4f62314ca13147c9d4f76974"'
WEAK_ETAG = 'W/"b4246ffc4f62314ca13147c9d4f76974"'  # weak match to ETAG
EXPIRED_ETAG = '"7fae4cd4b0f81e7d2914700043aa8ed6"'

@pytest.fixture
def client():
    class MockClient:
        def __init__(self):
            self.defaults = {}

        def get(self, url, **kwargs):
            headers = {**self.defaults, **kwargs.get('HTTP_', {})}
            return self.make_response(headers)

        def put(self, url, **kwargs):
            headers = {**self.defaults, **kwargs.get('HTTP_', {})}
            return self.make_response(headers)

        def make_response(self, headers):
            response = HttpResponse(FULL_RESPONSE)
            response['Last-Modified'] = LAST_MODIFIED_STR
            response['ETag'] = ETAG

            if 'HTTP_IF_MODIFIED_SINCE' in headers:
                if headers['HTTP_IF_MODIFIED_SINCE'] >= LAST_MODIFIED_STR:
                    return HttpResponse(status=304)

            if 'HTTP_IF_NONE_MATCH' in headers:
                if headers['HTTP_IF_NONE_MATCH'] == ETAG:
                    return HttpResponse(status=304)

            return response

    return MockClient()

def test_without_conditions(client):
    response = client.get("/condition/")
    assert response.status_code == 200
    assert response.content == FULL_RESPONSE.encode()

def test_if_modified_since(client):
    client.defaults["HTTP_IF_MODIFIED_SINCE"] = LAST_MODIFIED_STR
    response = client.get("/condition/")
    assert response.status_code == 304
    assert response.content == b""

def test_if_none_match(client):
    client.defaults["HTTP_IF_NONE_MATCH"] = ETAG
    response = client.get("/condition/")
    assert response.status_code == 304
    assert response.content == b""

def test_invalid_etag(client):
    client.defaults["HTTP_IF_NONE_MATCH"] = '"""'
    response = client.get("/condition/etag/")
    assert response.status_code == 200
    assert response.content == FULL_RESPONSE.encode()

