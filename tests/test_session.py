import io
import logging
from types import SimpleNamespace
from unittest import TestCase
from unittest.mock import patch

from test_reads import Account, account
from woob.exceptions import AppValidation, BrowserQuestion
from woob.tools.value import Value

from hoardling.connectors import connectors
from hoardling.terminal import main


class Session(TestCase):
    def setUp(self):
        self.enterContext(patch("resource.setrlimit"))
        self.addCleanup(logging.disable, logging.root.manager.disable)
        self.enterContext(patch.dict("os.environ", {}))
        self.output = io.StringIO()
        source = io.StringIO("y\n")
        source.isatty = self.output.isatty = lambda: True
        self.enterContext(patch("sys.stdin", source))
        self.enterContext(patch("sys.stderr", self.output))
        self.enterContext(patch("socket.socket.connect", side_effect=AssertionError))
        self.core = self.enterContext(connectors())

    def exercise(self, name, selected, challenge, answers, response, history):
        module = self.core.modules_loader.get_or_load_module(name).klass
        listing = self.enterContext(
            patch.object(module, "iter_accounts", side_effect=[challenge, [selected], [selected]])
        )
        records = self.enterContext(patch.object(module, "iter_history", side_effect=history))
        self.enterContext(patch("getpass.getpass", side_effect=answers))
        self.assertEqual(main(["--live", name, "--verify-balance"]), 0, self.output.getvalue())
        self.assertEqual(listing.call_count, 3)
        self.assertEqual(records.call_count, 2)
        self.assertEqual(self.output.getvalue().count("History returned 2 rows."), 2)
        self.assertIn("Balance matches", self.output.getvalue())
        self.assertIn("agree", self.output.getvalue())
        self.assertNotIn(response, self.output.getvalue())

    def test_fortuneo(self):
        from woob_modules.fortuneo.pages.accounts_list import TransactionApiPage

        payload = """[{"bookingDate":"2026-03-06","valueDate":"2026-03-06",
        "transactionDate":"2026-03-05","amount":{"value":"-4.50"},
        "label":{"originalLabel":"CAFE","simplifiedLabel":"CAFE"}}]"""
        self.exercise(
            "fortuneo",
            account(),
            BrowserQuestion(Value("code")),
            ["000", "000", "123456", "0,00"],
            "CAFE",
            lambda _: list(page(TransactionApiPage, payload).iter_history()) * 2,
        )

    def test_caisse(self):
        from woob_modules.caissedepargne.pages import TransactionsPage

        payload = """{"data":[{"date":"2026-03-05","dueDate":"2026-03-06",
        "text":"VIREMENT","parsedData":{"originalText":"VIREMENT"},"amount":"-4.50"}]}"""
        self.exercise(
            "caissedepargne",
            account(Account.TYPE_SAVINGS, "Livret A", "15.01"),
            AppValidation(),
            ["000", "000", "15.01"],
            "VIREMENT",
            lambda _: list(page(TransactionsPage, payload).iter_history()) * 2,
        )


def page(kind, payload):
    response = SimpleNamespace(
        url="https://synthetic.invalid/",
        headers={"content-type": "application/json; charset=utf-8"},
        text=payload,
    )
    return kind(SimpleNamespace(logger=None), response)
