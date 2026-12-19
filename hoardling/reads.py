from collections import Counter
from collections.abc import Callable, Iterable
from dataclasses import dataclass
from datetime import date
from decimal import Decimal
from enum import StrEnum
from typing import Protocol

from woob.capabilities.bank import Account, Transaction


class Target(StrEnum):
    FORTUNEO = "fortuneo"
    LIVRET_A = "caissedepargne"

    def matches(self, account: Account) -> bool:
        if self is Target.FORTUNEO:
            return bool(account.type == Account.TYPE_CHECKING)
        return bool(
            account.type == Account.TYPE_SAVINGS
            and " ".join(str(account.label).upper().split()) == "LIVRET A"
        )


class Reader(Protocol):
    def iter_accounts(self) -> Iterable[Account]: ...
    def iter_history(self, account: Account) -> Iterable[Transaction]: ...


class Inconclusive(Exception):
    pass


@dataclass(frozen=True, repr=False)
class Snapshot:
    account_id: str
    balance: Decimal
    entries: Counter[tuple[date, Decimal, str]]

    def compare(self, other: "Snapshot") -> str:
        if other.account_id != self.account_id:
            raise Inconclusive("The account changed between reads.")
        if self.balance != other.balance or self.entries != other.entries:
            raise Inconclusive("The two reads differ. Check the bank for new activity.")
        if not self.entries:
            raise Inconclusive("Both balances agree but no history was returned.")
        return "Balance and returned history agree across both reads in this session."


def read(bank: Reader, target: Target, report: Callable[[str], None]) -> Snapshot:
    accounts = list(bank.iter_accounts())
    report("Account list returned.")
    matches = [account for account in accounts if target.matches(account)]
    if not matches:
        raise Inconclusive("No matching account.")
    if len(matches) > 1:
        raise Inconclusive("Multiple matching accounts. No history requested.")
    account = matches[0]
    if not account.id:
        raise Inconclusive("Missing account identifier.")
    if account.currency != "EUR" or not money(account.balance):
        raise Inconclusive("No usable EUR balance.")
    report("One matching account with a EUR balance.")
    entries: Counter[tuple[date, Decimal, str]] = Counter()
    for transaction in bank.iter_history(account):
        if not isinstance(transaction.date, date) or not money(transaction.amount):
            raise Inconclusive("Incomplete history row.")
        entries[transaction.date, transaction.amount, str(transaction.label)] += 1
    report(f"History returned {entries.total()} rows.")
    return Snapshot(account.id, account.balance, entries)


def money(value: object) -> bool:
    return isinstance(value, Decimal) and value.is_finite()
