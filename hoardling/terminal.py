import argparse
import getpass
import logging
import os
import re
import resource
import sys
import warnings
from collections.abc import Callable, Sequence
from contextlib import redirect_stderr, redirect_stdout
from decimal import Decimal
from typing import Any, TextIO

from woob.exceptions import (
    ActionNeeded,
    AppValidation,
    AppValidationError,
    BrowserIncorrectPassword,
    BrowserInteraction,
    BrowserQuestion,
    BrowserUnavailable,
    NeedInteractive,
)

from .connectors import connectors
from .reads import Inconclusive, Snapshot, Target, read


def secret(prompt: str, terminal: TextIO) -> str:
    with warnings.catch_warnings():
        warnings.simplefilter("error", getpass.GetPassWarning)
        value = getpass.getpass(prompt, stream=terminal)
    if not value:
        raise EOFError
    return value


def first_read(
    bank: Any, target: Target, report: Callable[[str], None], terminal: TextIO
) -> Snapshot:
    try:
        return read(bank, target, report)
    except AppValidation:
        if target != Target.LIVRET_A:
            raise
        report("Review this sign-in in your bank app. Reject unexpected requests.")
        bank.config["resume"].set("1")
    except BrowserQuestion as challenge:
        keys = [field.id for field in challenge.fields]
        if keys not in (["code"], ["otp_sms"], ["otp_emv"]):
            raise
        bank.config[keys[0]].set(secret("Sign-in code (blank cancels): ", terminal))
    return read(bank, target, report)


def run(target: Target, terminal: TextIO, verify_balance: bool) -> None:
    def report(message: str) -> None:
        print(message, file=terminal, flush=True)

    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    os.environ.pop("SSLKEYLOGFILE", None)
    logging.disable(logging.CRITICAL)
    with (
        open(os.devnull, "w") as sink,
        redirect_stderr(sink),
        redirect_stdout(sink),
        connectors() as core,
    ):
        report(f"Hoardling / {target.value} / live account and history reads")
        report("The local Woob connector handles your login. Verify only sign-in requests.")
        params = {
            "login": secret("Customer ID: ", terminal),
            "password": secret("Bank password: ", terminal),
            "request_information": "1",
        }
        if target is Target.LIVRET_A:
            params["auth_type"] = "part"
        bank = core.load_backend(target.value, target.value, params)
        first = first_read(bank, target, report, terminal)
        if verify_balance:
            expected = secret("Expected balance in EUR (hidden): ", terminal).replace(",", ".")
            if not re.fullmatch(r"[+-]?[0-9]+(?:[.][0-9]{1,2})?", expected):
                raise Inconclusive("Invalid amount. Use euros with up to two decimals.")
            if first.balance != Decimal(expected):
                raise Inconclusive("Balance differs from the expected amount.")
            report("Balance matches the expected amount.")
        report("Read the same account again now? [y/N]")
        if input().strip().casefold() != "y":
            raise Inconclusive("First read complete. Refresh skipped.")
        report(first.compare(read(bank, target, report)))


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="hoardling",
        allow_abbrev=False,
        description="Check read-only bank access in a private terminal.",
    )
    parser.add_argument("--live", choices=list(Target), required=True)
    parser.add_argument(
        "--verify-balance", action="store_true", help="compare privately with a known EUR balance"
    )
    args = parser.parse_args(argv)
    if not (sys.stdin.isatty() and sys.stderr.isatty()):
        print("A private interactive terminal is required.", file=sys.stderr)
        return 2
    try:
        run(Target(args.live), sys.stderr, args.verify_balance)
        return 0
    except (KeyboardInterrupt, EOFError, getpass.GetPassWarning):
        message = "Cancelled. No further reads."
    except Inconclusive as result:
        message = str(result)
    except BrowserIncorrectPassword:
        message = "Sign-in rejected. Check with the bank before trying again."
    except AppValidationError:
        message = "Bank approval cancelled or expired."
    except (BrowserInteraction, NeedInteractive, ActionNeeded):
        message = "Additional bank interaction required. Stopped."
    except BrowserUnavailable:
        message = "Bank or connector unavailable."
    except Exception:  # noqa: BLE001
        message = "Probe failed. Technical details withheld for privacy."
    print(message, file=sys.stderr)
    return 1
