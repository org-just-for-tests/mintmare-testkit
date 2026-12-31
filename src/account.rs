//! Accounts and trustlines, written straight into the simulated ledger: the test `Env` has no
//! operation that makes either.
use soroban_sdk::{testutils::Address as _, xdr, Address, Env, TryFromVal};
use std::rc::Rc;

fn add(e: &Env, key: xdr::LedgerKey, data: xdr::LedgerEntryData) {
    let entry = xdr::LedgerEntry {
        data,
        last_modified_ledger_seq: 0,
        ext: xdr::LedgerEntryExt::V0,
    };
    e.host()
        .add_ledger_entry(&Rc::new(key), &Rc::new(entry), None)
        .expect("writing to the simulated ledger");
}

/// A new account that exists and holds no asset.
pub(crate) fn create(e: &Env) -> Address {
    // A generated address is unique in this `Env`, so its bytes make a unique account.
    let unique = xdr::ScAddress::from(&Address::generate(e));
    let xdr::ScAddress::Contract(xdr::ContractId(hash)) = unique else {
        unreachable!("`generate` gives contract addresses");
    };
    let account_id = xdr::AccountId(xdr::PublicKey::PublicKeyTypeEd25519(xdr::Uint256(hash.0)));
    add(
        e,
        xdr::LedgerKey::Account(xdr::LedgerKeyAccount {
            account_id: account_id.clone(),
        }),
        xdr::LedgerEntryData::Account(xdr::AccountEntry {
            account_id: account_id.clone(),
            balance: 0,
            flags: 0,
            home_domain: Default::default(),
            inflation_dest: None,
            num_sub_entries: 0,
            seq_num: xdr::SequenceNumber(0),
            thresholds: xdr::Thresholds([1; 4]),
            signers: xdr::VecM::default(),
            ext: xdr::AccountEntryExt::V0,
        }),
    );
    Address::try_from_val(e, &xdr::ScAddress::Account(account_id)).expect("an account address")
}

/// `None` if `who` is a contract.
pub(crate) fn id_of(who: &Address) -> Option<xdr::AccountId> {
    match xdr::ScAddress::from(who) {
        xdr::ScAddress::Account(id) => Some(id),
        _ => None,
    }
}

pub(crate) fn has_trustline(
    e: &Env,
    account_id: xdr::AccountId,
    asset: &xdr::TrustLineAsset,
) -> bool {
    let key = xdr::LedgerKey::Trustline(xdr::LedgerKeyTrustLine {
        account_id,
        asset: asset.clone(),
    });
    e.host()
        .get_ledger_entry(&Rc::new(key))
        .expect("reading the simulated ledger")
        .is_some()
}

/// An empty, authorised trustline.
pub(crate) fn open_trustline(
    e: &Env,
    account_id: xdr::AccountId,
    asset: xdr::TrustLineAsset,
    clawback: bool,
) {
    let mut flags = xdr::TrustLineFlags::AuthorizedFlag as u32;
    if clawback {
        flags |= xdr::TrustLineFlags::TrustlineClawbackEnabledFlag as u32;
    }
    add(
        e,
        xdr::LedgerKey::Trustline(xdr::LedgerKeyTrustLine {
            account_id: account_id.clone(),
            asset: asset.clone(),
        }),
        xdr::LedgerEntryData::Trustline(xdr::TrustLineEntry {
            account_id,
            asset,
            balance: 0,
            limit: i64::MAX,
            flags,
            ext: xdr::TrustLineEntryExt::V0,
        }),
    );
}
