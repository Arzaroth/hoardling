import io
import logging
from unittest import TestCase
from unittest.mock import Mock, patch

from test_reads import Account, account, payment
from woob.exceptions import (
    ActionNeeded,
    AppValidation,
    AppValidationExpired,
    BrowserIncorrectPassword,
    BrowserQuestion,
    BrowserUnavailable,
)
from woob.tools.value import Value

from hoardling.terminal import main


class Terminal(TestCase):
    def setUp(self):
        self.input = io.StringIO("y\n")
        self.output = io.StringIO()
        self.input.isatty = self.output.isatty = lambda: True
        self.enterContext(patch("sys.stdin", self.input))
        self.enterContext(patch("sys.stderr", self.output))
        self.enterContext(patch("resource.setrlimit"))
        self.enterContext(patch.dict("os.environ", {"SSLKEYLOGFILE": "ignored"}))
        self.addCleanup(logging.disable, logging.root.manager.disable)
        self.prompt = self.enterContext(patch("getpass.getpass", side_effect=["user", "pin"]))
        self.connect = self.enterContext(patch("hoardling.terminal.connectors"))
        self.core = self.connect.return_value.__enter__.return_value
        self.bank = self.core.load_backend.return_value
        self.bank.iter_accounts.return_value = [account()]
        self.bank.iter_history.return_value = [payment(), payment()]

    def run_live(self, target="fortuneo"):
        return main(["--live", target])

    def test_reads_both_times_without_leaking_details(self):
        def history(_account):
            print("sensitive dump")
            logging.getLogger("connector").error("sensitive log")
            return [payment()]

        self.bank.iter_history.side_effect = history
        with patch("sys.stdout", new_callable=io.StringIO) as stdout:
            self.assertEqual(self.run_live(), 0)
        self.assertEqual(stdout.getvalue(), "")
        self.assertEqual(self.bank.iter_history.call_count, 2)
        text = self.output.getvalue()
        self.assertIn("agree", text)
        for value in ("private", "sensitive", "user", "pin", "4.50"):
            self.assertNotIn(value, text)

    def test_no_terminal(self):
        self.input.isatty = lambda: False
        self.assertEqual(self.run_live(), 2)
        self.prompt.assert_not_called()
        self.connect.assert_not_called()

    def test_cancellation(self):
        self.prompt.side_effect = [""]
        self.assertEqual(self.run_live(), 1)
        self.core.load_backend.assert_not_called()

    def test_skip_refresh(self):
        self.input.seek(0)
        self.input.write("n\n")
        self.input.seek(0)
        self.assertEqual(self.run_live(), 1)
        self.bank.iter_accounts.assert_called_once_with()

    def test_one_supported_question(self):
        self.prompt.side_effect = ["user", "pin", "example"]
        self.bank.iter_accounts.side_effect = [
            BrowserQuestion(Value("code")),
            [account()],
            [account()],
        ]
        self.assertEqual(self.run_live(), 0)
        self.bank.config["code"].set.assert_called_once_with("example")

    def test_approval(self):
        book = account(Account.TYPE_SAVINGS, "Livret A")
        self.bank.iter_accounts.side_effect = [AppValidation(), [book], [book]]
        self.assertEqual(self.run_live("caissedepargne"), 0)
        self.bank.config["resume"].set.assert_called_once()
        self.assertEqual(self.core.load_backend.call_args.args[2]["auth_type"], "part")

    def test_challenge_is_not_replayed(self):
        self.prompt.side_effect = ["user", "pin", "example"]
        self.bank.iter_accounts.side_effect = BrowserQuestion(Value("code"))
        self.assertEqual(self.run_live(), 1)
        self.assertEqual(self.bank.iter_accounts.call_count, 2)
        self.assertEqual(self.prompt.call_count, 3)

    def test_failures_are_redacted(self):
        for error in (
            BrowserQuestion(Value("unrecognized")),
            AppValidation(),
            AppValidationExpired(),
            ActionNeeded("sensitive"),
            BrowserUnavailable("sensitive"),
            BrowserIncorrectPassword("sensitive"),
            RuntimeError("sensitive"),
        ):
            with self.subTest(error=type(error)):
                self.prompt.side_effect = ["user", "pin"]
                self.bank.iter_accounts = Mock(side_effect=error)
                self.assertEqual(self.run_live(), 1)
                self.bank.iter_accounts.assert_called_once_with()
                self.assertNotIn("sensitive", self.output.getvalue())

    def test_optional_private_balance_check(self):
        for value, code in (("42.11", 1), ("1e3", 1), ("0,00", 0)):
            self.prompt.side_effect = ["user", "pin", value]
            result = main(["--live", "fortuneo", "--verify-balance"])
            self.assertEqual(result, code)
            self.assertNotIn(value, self.output.getvalue())
