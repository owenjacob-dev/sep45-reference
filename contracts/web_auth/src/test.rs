#![cfg(test)]
extern crate std;

use soroban_sdk::{
    testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation, MockAuth, MockAuthInvoke},
    Address, Env, IntoVal, Map, String, Symbol,
};

use crate::{WebAuthContract, WebAuthContractClient, WebAuthError};

fn create_client<'a>(env: &Env) -> WebAuthContractClient<'a> {
    let id = env.register(WebAuthContract, ());
    WebAuthContractClient::new(env, &id)
}

/// The arguments of a challenge without a client domain.
fn challenge_args(env: &Env, account: &Address, server: &Address) -> Map<Symbol, String> {
    let mut args = Map::new(env);
    args.set(Symbol::new(env, "account"), account.to_string());
    args.set(
        Symbol::new(env, "home_domain"),
        String::from_str(env, "stellar-key-recovery.com"),
    );
    args.set(
        Symbol::new(env, "web_auth_domain"),
        String::from_str(env, "api.stellar-key-recovery.com"),
    );
    args.set(
        Symbol::new(env, "web_auth_domain_account"),
        server.to_string(),
    );
    args.set(Symbol::new(env, "nonce"), String::from_str(env, "nonce"));
    args
}

/// The invocation an address authorizes: web_auth_verify on contract with args.
fn verify_invocation<'a>(
    env: &Env,
    contract: &'a Address,
    args: &Map<Symbol, String>,
) -> MockAuthInvoke<'a> {
    MockAuthInvoke {
        contract,
        fn_name: "web_auth_verify",
        args: (args.clone(),).into_val(env),
        sub_invokes: &[],
    }
}

#[test]
fn requires_the_auth_of_the_account_and_the_server() {
    let env = Env::default();
    env.mock_all_auths();
    let client = create_client(&env);
    let (account, server) = (Address::generate(&env), Address::generate(&env));
    let args = challenge_args(&env, &account, &server);

    client.web_auth_verify(&args);

    let invocation = AuthorizedInvocation {
        function: AuthorizedFunction::Contract((
            client.address.clone(),
            Symbol::new(&env, "web_auth_verify"),
            (args.clone(),).into_val(&env),
        )),
        sub_invocations: std::vec![],
    };
    assert_eq!(
        env.auths(),
        std::vec![(account, invocation.clone()), (server, invocation)]
    );
}

#[test]
fn requires_the_auth_of_the_client_domain_account_when_there_is_one() {
    let env = Env::default();
    env.mock_all_auths();
    let client = create_client(&env);
    let (account, server, client_domain) = (
        Address::generate(&env),
        Address::generate(&env),
        Address::generate(&env),
    );
    let mut args = challenge_args(&env, &account, &server);
    args.set(
        Symbol::new(&env, "client_domain"),
        String::from_str(&env, "wallet.example.com"),
    );
    args.set(
        Symbol::new(&env, "client_domain_account"),
        client_domain.to_string(),
    );

    client.web_auth_verify(&args);

    let addresses: std::vec::Vec<Address> = env.auths().into_iter().map(|(a, _)| a).collect();
    assert_eq!(addresses, std::vec![account, server, client_domain]);
}

#[test]
fn fails_without_the_auth_of_the_account() {
    let env = Env::default();
    let client = create_client(&env);
    let (account, server) = (Address::generate(&env), Address::generate(&env));
    let args = challenge_args(&env, &account, &server);

    let invoke = verify_invocation(&env, &client.address, &args);
    env.mock_auths(&[MockAuth {
        address: &server,
        invoke: &invoke,
    }]);
    assert!(client.try_web_auth_verify(&args).is_err());
}

#[test]
fn fails_without_the_auth_of_the_server() {
    let env = Env::default();
    let client = create_client(&env);
    let (account, server) = (Address::generate(&env), Address::generate(&env));
    let args = challenge_args(&env, &account, &server);

    let invoke = verify_invocation(&env, &client.address, &args);
    env.mock_auths(&[MockAuth {
        address: &account,
        invoke: &invoke,
    }]);
    assert!(client.try_web_auth_verify(&args).is_err());
}

#[test]
fn fails_without_the_auth_of_the_client_domain_account() {
    let env = Env::default();
    let client = create_client(&env);
    let (account, server, client_domain) = (
        Address::generate(&env),
        Address::generate(&env),
        Address::generate(&env),
    );
    let mut args = challenge_args(&env, &account, &server);
    args.set(
        Symbol::new(&env, "client_domain_account"),
        client_domain.to_string(),
    );

    let invoke = verify_invocation(&env, &client.address, &args);
    env.mock_auths(&[
        MockAuth {
            address: &account,
            invoke: &invoke,
        },
        MockAuth {
            address: &server,
            invoke: &invoke,
        },
    ]);
    assert!(client.try_web_auth_verify(&args).is_err());
}

#[test]
fn fails_without_the_account() {
    let env = Env::default();
    env.mock_all_auths();
    let client = create_client(&env);
    let mut args = challenge_args(&env, &Address::generate(&env), &Address::generate(&env));
    args.remove(Symbol::new(&env, "account"));

    assert!(matches!(
        client.try_web_auth_verify(&args),
        Err(Ok(WebAuthError::MissingArgument))
    ));
}

#[test]
fn fails_without_the_server_account() {
    let env = Env::default();
    env.mock_all_auths();
    let client = create_client(&env);
    let mut args = challenge_args(&env, &Address::generate(&env), &Address::generate(&env));
    args.remove(Symbol::new(&env, "web_auth_domain_account"));

    assert!(matches!(
        client.try_web_auth_verify(&args),
        Err(Ok(WebAuthError::MissingArgument))
    ));
}
