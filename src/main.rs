// Suppose we have logs:
// System(requestid):
// - trace
// - error
// App(requestid):
// - trace
// - error
// - journal (human-readable summary)

// There is a prototype of a thing that can:
// - parse logs
// - filter
//  -- by requestid
//  -- by errors
//  -- by account changes (buy/sell)

// Data model:
// - User (userid, name)
// - Things
//  -- Asset (assetid, name)
//  -- Backet (assetid, quantity)
//      comment{-- Ownership (assetid, owner userid, quantity)}
//  -- Supply table (assetid for assetid, seller userid)
//  -- Demand table (assetid for assetid, buyer userid)
// - App operation
//  -- Journal
//   --- Create a user userid with authorized capital of 10usd and above
//   --- Delete a user
//   --- Register an assetid with liquidity of 50usd and above
//   --- Delete an assetid (the whole asset must belong to the user)
//   --- Deposit usd for userid (usd (aka US dollar) is a kind of asset)
//   --- Withdraw usd for userid
//   --- Buy an asset
//   --- Sell an asset
//  -- Trace
//   --- Connect to the exchange
//   --- Fetch data from the exchange
//   --- Local correctness check (pre-empting errors in the response)
//   --- Send a request to the exchange
//   --- Get a response from the exchange
//  -- Error
//   --- no asset
//   --- system error
// - System operation
//  -- Trace
//   --- Send a request
//   --- Get a response
//  -- Error
//   --- no network
//   --- access denied
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Placeholder для экспериментов с cli");

    let parsing_demo = r#"[UserBackets{"user_id":"Bob","backets":[Backet{"asset_id":"milk","count":3,},],},]"#;
    let announcements = analysis::parse::just_parse::<analysis::parse::Announcements>(parsing_demo)
        .map_err(|()| "failed to parse the demo announcements")?;
    println!("demo-parsed: {:?}", announcements);

    let args = std::env::args().collect::<Vec<_>>();
    let filename = args.get(1).ok_or("usage: cli <logfile>")?;
    println!("Trying opening file '{}' from directory '{}'", filename, std::env::current_dir()?.to_string_lossy());
    let file = std::fs::File::open(filename)?;

    let logs = analysis::read_log(file, analysis::ReadMode::All, &[]);
    println!("got logs:");
    logs.iter().for_each(|parsed| println!("  {:?}", parsed));
    Ok(())
}
