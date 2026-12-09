mod benchmark;
mod stamp;
mod words;

use unlucky_commit::{
    GitCommit, GitHashFn, HashSearchWorker, HashSpec, ParseHashSpecErr, Sha1, Sha256,
};
use std::{
    env,
    io::Write,
    path::Path,
    process::{self, Command, Stdio},
};

fn usage() -> ! {
    eprintln!(
        "\
        Usage: unlucky_commit [commit-hash-prefix | --word [length] | --date | --time | --day]\n\
        \n\
        `--date` gives HEAD a hash starting with today's date as YYYMMDD (year without its \
        millennium, e.g. 0261209); `--time` uses YY, the month as one hex digit (1-9, a-c), DDHHmm (e.g. 26c091017).\n\
        \n\
        `--day` gives HEAD YYMMDD plus a per-day counter digit (a, b, c, d, e, f, then 0-9), \
        e.g. 261209a, 261209b, ... A counter is only used up by earlier commits in the history.\n\
        \n\
        `--word` gives HEAD a random, never-before-used 1337-speak hash made of dictionary words \
        (default length 7; dictionary from $UNLUCKY_WORDLIST or /usr/share/dict/words; used \
        hashes are tracked in `.git/unlucky-words`).\n\
        \n\
        `commit-hash-prefix` must contain hex characters, underscores, 'n's, 'o's, 'p's, 'x's, \
        and at most one '+'. An underscore indicates that the hash may have any value in the given \
        position; 'n' indicates that it must have a decimal digit (0-9); 'o' indicates that it \
        must have an octal digit (0-7); 'p' indicates that it must have a positive decimal digit \
        (1-9); 'x' indicates that it must have a hex letter (a-f); and '+' repeats the preceding \
        symbol to fill the remaining length of the hash (e.g. '0en+' or '_+0000').
            "
    );
    process::exit(1)
}
fn main() -> Result<(), ParseHashSpecErr> {
    let args = env::args().collect::<Vec<String>>();
    let maybe_prefix = match args.as_slice() {
        [_, arg] if arg == "--benchmark" => {
            benchmark::run_benchmark();
            process::exit(0)
        }
        [_, arg] if arg == "-h" || arg == "--help" => usage(),
        [_, flag] if flag == "--date" => return run_stamp_mode(stamp::date_prefix),
        [_, flag] if flag == "--day" => return run_day_mode(),
        [_, flag] if flag == "--time" => return run_stamp_mode(stamp::time_prefix),
        [_, flag] if flag == "--word" => return run_word_mode(words::DEFAULT_LENGTH),
        [_, flag, len] if flag == "--word" => match len.parse() {
            Ok(len) if (2..=40).contains(&len) => return run_word_mode(len),
            _ => usage(),
        },
        [_, prefix] => Some(prefix.as_str()),
        [_] => None,
        _ => usage(),
    };

    let existing_commit = spawn_git(&["cat-file", "commit", "HEAD"], None);
    if looks_like_sha256_repository(&existing_commit) {
        run_unlucky_commit::<Sha256>(&existing_commit, maybe_prefix).map(drop)
    } else {
        run_unlucky_commit::<Sha1>(&existing_commit, maybe_prefix).map(drop)
    }
}

fn git_now() -> String {
    // The ident line ends with "<unix seconds> <tz offset>".
    let ident = String::from_utf8(spawn_git(&["var", "GIT_COMMITTER_IDENT"], None)).unwrap();
    let mut tail = ident.split_whitespace().rev().take(2).collect::<Vec<_>>();
    tail.reverse();
    tail.join(" ")
}

fn amend_head(prefix: &str) -> Result<String, ParseHashSpecErr> {
    let existing_commit = spawn_git(&["cat-file", "commit", "HEAD"], None);
    if looks_like_sha256_repository(&existing_commit) {
        run_unlucky_commit::<Sha256>(&existing_commit, Some(prefix))
    } else {
        run_unlucky_commit::<Sha1>(&existing_commit, Some(prefix))
    }
}

fn load_ledger() -> words::Ledger {
    let path = String::from_utf8(spawn_git(&["rev-parse", "--git-path", "unlucky-words"], None))
        .unwrap();
    words::Ledger::load(path.trim_end().into())
}

fn run_stamp_mode(
    make_prefix: fn(&str) -> Option<String>,
) -> Result<(), ParseHashSpecErr> {
    let prefix = make_prefix(&git_now()).expect("couldn't parse git's idea of the current date");
    let hash = amend_head(&prefix)?;
    println!("📅 {prefix} ({hash})");
    Ok(())
}

fn run_day_mode() -> Result<(), ParseHashSpecErr> {
    let day = stamp::day_prefix(&git_now()).expect("couldn't parse git's idea of the current date");
    // Counters are taken only by earlier commits, so re-running on HEAD keeps its counter.
    let history = String::from_utf8(spawn_git(&["rev-list", "HEAD"], None)).unwrap();
    let head = history.lines().next().unwrap_or_default().to_string();
    let used: Vec<&str> = history.lines().skip(1).filter(|h| h.starts_with(&day)).collect();
    let free = "abcdef0123456789".chars().find_map(|digit| {
        let prefix = format!("{day}{digit}");
        (!used.iter().any(|h| h.starts_with(&prefix))).then_some((digit, prefix))
    });
    let Some((digit, prefix)) = free else {
        eprintln!("All 16 hashes for {day} are used up. Go home.");
        process::exit(1)
    };
    if head.starts_with(&prefix) {
        println!("📆 {prefix} (already commit '{digit}' of {day}, {head})");
        return Ok(());
    }
    let hash = amend_head(&prefix)?;
    println!("📆 {prefix} (commit '{digit}' of {day}, {hash})");
    Ok(())
}

fn run_word_mode(len: usize) -> Result<(), ParseHashSpecErr> {
    let wordlist = env::var("UNLUCKY_WORDLIST").unwrap_or_else(|_| words::DEFAULT_WORDLIST.into());
    let dict = words::Dictionary::load(Path::new(&wordlist), len).unwrap_or_else(|e| {
        eprintln!("Can't read wordlist {wordlist}: {e}");
        process::exit(1)
    });
    if dict.is_empty() {
        eprintln!("No words in {wordlist} can be spelled in hex-leet. Tragic.");
        process::exit(1)
    }

    let mut ledger = load_ledger();
    let existing_commit = spawn_git(&["cat-file", "commit", "HEAD"], None);
    let mut rng = words::Rng::new();

    for _ in 0..100_000 {
        let Some((phrase, prefix)) = dict.random_prefix(&mut rng, len) else {
            continue;
        };
        // Skip prefixes we've handed out before, or that already name some git object.
        if ledger.contains(&prefix)
            || !spawn_git(&["rev-parse", &format!("--disambiguate={prefix}")], None).is_empty()
        {
            continue;
        }

        let hash = if looks_like_sha256_repository(&existing_commit) {
            run_unlucky_commit::<Sha256>(&existing_commit, Some(&prefix))?
        } else {
            run_unlucky_commit::<Sha1>(&existing_commit, Some(&prefix))?
        };
        ledger.record(&prefix, &phrase, &hash).unwrap_or_else(|e| {
            eprintln!("Warning: couldn't update the hash ledger: {e}");
        });
        println!(
            "🎩 {prefix} = \"{phrase}\" ({} words in the dictionary, hash #{} in your hall of fame)",
            dict.word_count(),
            ledger.len()
        );
        return Ok(());
    }
    eprintln!("Ran out of fresh words. Your hall of fame is impressively full.");
    process::exit(1)
}

fn run_unlucky_commit<H: GitHashFn>(
    existing_commit: &[u8],
    maybe_prefix: Option<&str>,
) -> Result<String, ParseHashSpecErr> {
    let hash_spec: HashSpec<H> = maybe_prefix
        .map(str::parse)
        .transpose()?
        .unwrap_or_default();

    if let Some(found_commit) = HashSearchWorker::new(existing_commit, hash_spec).search() {
        let new_hash = found_commit.hex_hash();
        let new_git_oid = spawn_git(
            &["hash-object", "-t", "commit", "-w", "--stdin"],
            Some(found_commit.object()),
        );

        assert_eq!(
            new_hash.as_bytes(),
            &new_git_oid[0..new_hash.len()],
            "Found a matching commit, but git unexpectedly computed a different hash for it",
        );

        // Do an atomic ref update to ensure that no work gets lost, e.g. if someone forgot the tool was running
        // and made new commits in the meantime.
        spawn_git(
            &[
                "update-ref",
                "-m",
                "amend with unlucky_commit",
                "HEAD",
                &new_hash,
                &GitCommit::<H>::new(existing_commit).hex_hash(),
            ],
            None,
        );

        Ok(new_hash)
    } else {
        eprintln!(
            "Sorry, failed to find a commit matching the given prefix despite searching hundreds \
            of trillions of possible commits. Hopefully you haven't just been sitting here \
            waiting the whole time."
        );
        process::exit(1)
    }
}

fn spawn_git(args: &[&str], stdin: Option<&[u8]>) -> Vec<u8> {
    let mut child = Command::new("git")
        .args(args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    if let Some(input) = stdin {
        child.stdin.as_mut().unwrap().write_all(input).unwrap();
    }

    let output = child.wait_with_output().unwrap();

    if !output.status.success() {
        panic!("git finished with non-zero exit code: {:?}", args);
    }

    output.stdout
}

fn looks_like_sha256_repository(commit: &[u8]) -> bool {
    // Try to determine whether the repository uses the SHA1 or SHA256 object format, based on
    // the commit data.
    // SHA256 repositories are still very experimental, and the way that this gets detected
    // might need to change in the future when repositories can contain both SHA1 and SHA256
    // objects. For now, it should be sufficient to parse the `tree` hash from the first line
    // of the commit.
    commit.iter().position(|&char| char == b'\n') == Some("tree ".len() + 64)
}
