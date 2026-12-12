"""wptrunner product for the Zip browser engine.

wptrunner starts ``zip webdriver`` on a free port and drives it over the W3C
WebDriver protocol. Install this package into the Python environment that
runs ``./wpt``; the root ``wpt`` wrapper does that automatically.
"""

from __future__ import annotations

import os
from pathlib import Path

from wptrunner.browsers.base import WebDriverBrowser
from wptrunner.executors import executor_kwargs as base_executor_kwargs
from wptrunner.executors.executorwebdriver import WebDriverTestharnessExecutor
from wptrunner.products import Product

# tests/tools/wptrunner-zip/wptrunner_zip/__init__.py -> repository root
_REPO_ROOT = Path(__file__).resolve().parents[4]
DEFAULT_BINARY = _REPO_ROOT / "target" / "debug" / "zip"


def binary_path(kwargs):
    """Returns the Zip binary from ``--binary`` or the debug build."""
    return kwargs.get("binary") or str(DEFAULT_BINARY)


class ZipBrowser(WebDriverBrowser):
    """Launches the Zip WebDriver server for wptrunner."""

    def make_command(self):
        return [self.webdriver_binary, "webdriver", "--port", str(self.port)]


def check_args(**kwargs):
    """Fails early when the Zip binary is missing."""
    path = binary_path(kwargs)
    if not os.path.isfile(path):
        raise ValueError(
            f"Zip binary not found at {path}; run `cargo build` or pass --binary"
        )
    if not os.access(path, os.X_OK):
        raise ValueError(f"Zip binary at {path} is not executable")


def browser_kwargs(logger, test_type, run_info_data, **kwargs):
    """Hands the server command to wptrunner's WebDriver browser."""
    return {
        "webdriver_binary": binary_path(kwargs),
        # Zip has no proxy support yet, so do not advertise PAC.
        "supports_pac": False,
    }


def executor_kwargs(logger, test_type, test_environment, run_info_data, *,
                    subsuite, **kwargs):
    """Requests a Zip session and passes the server config through."""
    rv = base_executor_kwargs(test_type, test_environment, run_info_data,
                              subsuite, **kwargs)
    rv["capabilities"] = {"browserName": "zip"}
    return rv


def timeout_multiplier(test_type, run_info_data, **kwargs):
    return 1.0


def env_extras(**kwargs):
    return []


def get_product():
    """Entry point for the ``wptrunner.products`` group."""
    return Product(
        name="zip",
        browser_classes={None: ZipBrowser},
        check_args=check_args,
        get_browser_kwargs=browser_kwargs,
        get_executor_kwargs=executor_kwargs,
        env_options={"host": "web-platform.test", "bind_address": True},
        get_env_extras=env_extras,
        get_timeout_multiplier=timeout_multiplier,
        executor_classes={"testharness": WebDriverTestharnessExecutor},
    )
