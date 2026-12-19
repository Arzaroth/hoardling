from datetime import date
from decimal import Decimal
from unittest import TestCase
from unittest.mock import Mock

from woob.capabilities.bank import Account, Transaction
from woob.capabilities.base import NotAvailable

from hoardling.reads import Inconclusive, Target, read


def account(kind=Account.TYPE_CHECKING, label="Personal", balance="0.00"):
    result = Account("private-id")
    result.label = label
    result.type = kind
    result.balance = Decimal(balance)
    result.currency = "EUR"
    return result


def payment(amount="-4.50"):
    row = Transaction()
    row.amount = Decimal(amount)
    row.label = "private merchant"
    row.date = date(2026, 3, 5)
    return row


class Reads(TestCase):
    def setUp(self):
        self.target = account()
        self.bank = Mock(spec=["iter_accounts", "iter_history"])
        self.bank.iter_accounts.return_value = [self.target]
        self.bank.iter_history.return_value = [payment(), payment()]
        self.lines = []

    def snapshot(self, target=Target.FORTUNEO):
        return read(self.bank, target, self.lines.append)

    def test_duplicates_survive_and_stay_private(self):
        first = self.snapshot()
        self.assertEqual(first.entries.total(), 2)
        self.assertIn("agree", first.compare(self.snapshot()))
        for sensitive in ("private", "4.50", "2026", "0.00"):
            self.assertNotIn(sensitive, str(self.lines) + repr(first))

    def test_livret_is_distinct_from_other_savings(self):
        book = account(Account.TYPE_SAVINGS, "Livret  A")
        self.bank.iter_accounts.return_value += [
            account(Account.TYPE_SAVINGS, "Livret A bis"),
            book,
        ]
        self.snapshot(Target.LIVRET_A)
        self.bank.iter_history.assert_called_once_with(book)

    def test_no_guessing(self):
        for candidates in ([], [account(), account()]):
            self.bank.iter_accounts.return_value = candidates
            with self.assertRaises(Inconclusive):
                self.snapshot()
        self.bank.iter_history.assert_not_called()

    def test_unknown_balance_or_id(self):
        for key, value in (("balance", NotAvailable), ("currency", "USD"), ("id", "")):
            item = account()
            setattr(item, key, value)
            self.bank.iter_accounts.return_value = [item]
            with self.assertRaises(Inconclusive):
                self.snapshot()

    def test_missing_transaction_fields(self):
        self.bank.iter_history.return_value = [Transaction()]
        with self.assertRaises(Inconclusive):
            self.snapshot()

    def test_order_does_not_matter(self):
        self.bank.iter_history.return_value = [payment(), payment("9.00")]
        first = self.snapshot()
        self.bank.iter_history.return_value.reverse()
        self.assertIn("agree", first.compare(self.snapshot()))

    def test_lost_duplicate_or_changed_account_fails(self):
        first = self.snapshot()
        self.bank.iter_history.return_value.pop()
        with self.assertRaisesRegex(Inconclusive, "differ"):
            first.compare(self.snapshot())
        self.target.id = "new"
        with self.assertRaisesRegex(Inconclusive, "account changed"):
            first.compare(self.snapshot())

    def test_no_history_is_inconclusive(self):
        self.bank.iter_history.return_value = []
        first = self.snapshot()
        with self.assertRaisesRegex(Inconclusive, "no history"):
            first.compare(self.snapshot())
