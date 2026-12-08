use super::*;

macro_rules! test_commit_without_signature {
    () => {
        "\
            tree 0123456701234567012345670123456701234567\n\
            parent 7654321076543210765432107654321076543210\n\
            author Foo Bár <foo@example.com> 1513980859 -0500\n\
            committer Baz Qux <baz@example.com> 1513980898 -0500\n\
            \n\
            Do a thing\n\
            \n\
            Makes some changes to the foo feature{static_padding}{dynamic_padding}\n"
    };
}

macro_rules! test_commit_with_signature {
    () => {
        "\
            tree 0123456701234567012345670123456701234567\n\
            parent 7654321076543210765432107654321076543210\n\
            author Foo Bár <foo@example.com> 1513980859 -0500\n\
            committer Baz Qux <baz@example.com> 1513980898 -0500\n\
            gpgsig -----BEGIN PGP SIGNATURE-----\n \
            \n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            =AAAA\n \
            -----END PGP SIGNATURE-----{static_padding}{dynamic_padding}\n\
            \n\
            Do a thing\n\
            \n\
            Makes some changes to the foo feature\n"
    };
}

macro_rules! test_commit_with_signature_and_multiple_parents {
    () => {
        "\
            tree 0123456701234567012345670123456701234567\n\
            parent 7654321076543210765432107654321076543210\n\
            parent 2468246824682468246824682468246824682468\n\
            author Foo Bár <foo@example.com> 1513980859 -0500\n\
            committer Baz Qux <baz@example.com> 1513980898 -0500\n\
            gpgsig -----BEGIN PGP SIGNATURE-----\n \
            \n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n \
            =AAAA\n \
            -----END PGP SIGNATURE-----{static_padding}{dynamic_padding}\n\
            \n\
            Do a thing\n\
            \n\
            Makes some changes to the foo feature\n"
    };
}

macro_rules! test_commit_with_gpg_stuff_in_message {
    () => {
        "\
            tree 0123456701234567012345670123456701234567\n\
            parent 7654321076543210765432107654321076543210\n\
            author Foo Bár <foo@example.com> 1513980859 -0500\n\
            committer Baz Qux <baz@example.com> 1513980898 -0500\n\
            \n\
            For no particular reason, this commit message looks like a GPG signature.\n\
            gpgsig -----END PGP SIGNATURE-----\n\
            \n\
            So anyway, that's fun.{static_padding}{dynamic_padding}\n"
    };
}

macro_rules! test_commit_with_gpg_stuff_in_email {
    () => {
        "\
            tree 0123456701234567012345670123456701234567\n\
            parent 7654321076543210765432107654321076543210\n\
            author Foo Bár <-----END PGP SIGNATURE-----@example.com> 1513980859 -0500\n\
            committer Baz Qux <baz@example.com> 1513980898 -0500\n\
            \n\
            For no particular reason, the commit author's email has a GPG signature marker.\
            {static_padding}{dynamic_padding}\n"
    };
}

macro_rules! pathological_commit {
    () => {
        "\
            tree 0123456701234567012345670123456701234567\n\
            parent 7654321076543210765432107654321076543210\n\
            author Foo Bár <foo@example.com> 1513980859 -0500\n\
            committer Baz Qux <baz@example.com> 1513980898 -0500\n\
            \n\
            This commit is a pathological case for `ProcessedCommit`\n\
            \n\
            If it adds 41 bytes of static padding, then the total length of the \n\
            commit will be 999 bytes, and the dynamic padding that follows it \n\
            will start one byte too soon to be 64-byte aligned. If it adds 42 bytes \n\
            of static padding, then the total length of the commit will be 1000 bytes. \n\
            Since this is now a four-digit number, it will add an additional byte to the \n\
            header, so the dynamic padding will start one byte too late to be 64-byte \n\
            aligned. We should detect this case and add 105 bytes of static padding, \n\
            to ensure that the dynamic padding is aligned. This is the only case where \n\
            ProcessedCommit will add more than 63 bytes of static padding.{static_padding}{dynamic_padding}\n\n\n"
    };
}

#[test]
fn search_failure() {
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_with_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "0102034".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        None
    );
}

#[test]
fn search_success_without_gpg_signature() {
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "  \t                                             "
            )
            .into_bytes(),
            hash: [0x8f1e428e, 0xc25b1ea8, 0x8389165e, 0xeb3fbdff, 0xbf7c3267]
        })
    );
}

#[test]
fn search_success_sha256_without_gpg_signature() {
    assert_eq!(
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "      \t                                         "
            )
            .into_bytes(),
            hash: [
                0x8d84635e, 0x3c969997, 0x8993a0b2, 0x7b144cd1, 0x97abdfdc, 0x88223259, 0x116651b4,
                0x0076f9f6
            ]
        })
    );
}

#[test]
fn search_success_with_placeholders_in_spec() {
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428__2".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "  \t                                             "
            )
            .into_bytes(),
            hash: [0x8f1e428e, 0xc25b1ea8, 0x8389165e, 0xeb3fbdff, 0xbf7c3267]
        })
    );
}

#[test]
fn search_success_after_many_iterations() {
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "000000".parse().unwrap(),
        )
        .with_capped_search_space(1 << 24)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding =
                    "\t\t\t\t\t\t \t \t\t\t    \t \t \t\t\t\t                        "
            )
            .into_bytes(),
            hash: [0x000000a2, 0x56d137b6, 0xcf22aa10, 0xf59b0c5f, 0xecb860b6]
        })
    );
}

#[test]
fn search_success_with_large_padding_specifier() {
    assert_eq!(
        HashSearchWorker::<Sha1> {
            processed_commit: ProcessedCommit::new(
                format!(
                    test_commit_without_signature!(),
                    static_padding = "",
                    dynamic_padding = ""
                )
                .as_bytes()
            ),
            hash_spec: "00".parse().unwrap(),
            search_space: (1 << 40)..((1 << 40) + 256)
        }
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "\t  \t \t                                         \t"
            )
            .into_bytes(),
            hash: [0x008429bb, 0x16236716, 0x20cd203e, 0x57d62217, 0x4ba2b8c3]
        })
    );
}

#[test]
fn search_success_with_full_spec_and_no_capped_space() {
    // If this test keeps running and never finishes, it might indicate a bug in the lame-duck thread
    // signalling (where a single thread finds a match, but the other threads don't realize that they
    // were supposed to stop searching)
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428ec25b1ea88389165eeb3fbdffbf7c3267".parse().unwrap(),
        )
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "  \t                                             "
            )
            .into_bytes(),
            hash: [0x8f1e428e, 0xc25b1ea8, 0x8389165e, 0xeb3fbdff, 0xbf7c3267]
        })
    );
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_without_gpg_signature_gpu_cpu_parity() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_without_gpg_signature_gpu_cpu_parity_sha256() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}

#[test]
fn search_success_with_multi_word_spec() {
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428ec".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "  \t                                             "
            )
            .into_bytes(),
            hash: [0x8f1e428e, 0xc25b1ea8, 0x8389165e, 0xeb3fbdff, 0xbf7c3267]
        })
    );
}

#[test]
fn search_success_with_multi_word_spec_sha256() {
    assert_eq!(
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635e3c969".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "      \t                                         "
            )
            .into_bytes(),
            hash: [
                0x8d84635e, 0x3c969997, 0x8993a0b2, 0x7b144cd1, 0x97abdfdc, 0x88223259, 0x116651b4,
                0x0076f9f6
            ]
        })
    );
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_with_multi_word_spec_gpu_cpu_parity() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428ec".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428ec".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_with_multi_word_spec_gpu_cpu_parity_sha256() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635e3c969".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635e3c969".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}

#[test]
fn search_success_with_gpg_signature() {
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_with_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "495fb".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_with_signature!(),
                static_padding = " ".repeat(31),
                dynamic_padding = "      \t\t                                        "
            )
            .into_bytes(),
            hash: [0x495fb74a, 0x51f99d4f, 0xf837bf24, 0x39c7b946, 0xe39f56a7]
        })
    );
}

#[test]
fn split_search_space_uneven() {
    assert_eq!(
        HashSearchWorker::<Sha1> {
            processed_commit: ProcessedCommit::new(
                format!(
                    test_commit_with_signature!(),
                    static_padding = "",
                    dynamic_padding = ""
                )
                .as_bytes()
            ),
            hash_spec: Default::default(),
            search_space: 0..100,
        }
        .split_search_space(3)
        .collect::<Vec<_>>(),
        vec![
            HashSearchWorker {
                processed_commit: ProcessedCommit::new(
                    format!(
                        test_commit_with_signature!(),
                        static_padding = "",
                        dynamic_padding = ""
                    )
                    .as_bytes()
                ),
                hash_spec: Default::default(),
                search_space: 0..33,
            },
            HashSearchWorker {
                processed_commit: ProcessedCommit::new(
                    format!(
                        test_commit_with_signature!(),
                        static_padding = "",
                        dynamic_padding = ""
                    )
                    .as_bytes()
                ),
                hash_spec: Default::default(),
                search_space: 33..66,
            },
            HashSearchWorker {
                processed_commit: ProcessedCommit::new(
                    format!(
                        test_commit_with_signature!(),
                        static_padding = "",
                        dynamic_padding = ""
                    )
                    .as_bytes()
                ),
                hash_spec: Default::default(),
                search_space: 66..100,
            }
        ]
    )
}

#[test]
fn processed_commit_without_gpg_signature() {
    assert_eq!(
        ProcessedCommit::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
        )
        .commit(),
        format!(
            test_commit_without_signature!(),
            static_padding = " ".repeat(61),
            dynamic_padding = "\t".repeat(48)
        )
        .into_bytes()
    )
}

#[test]
fn processed_commit_with_gpg_signature() {
    assert_eq!(
        ProcessedCommit::new(
            format!(
                test_commit_with_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes()
        )
        .commit(),
        format!(
            test_commit_with_signature!(),
            static_padding = " ".repeat(31),
            dynamic_padding = "\t".repeat(48),
        )
        .into_bytes()
    );
}

#[test]
fn processed_commit_already_padded() {
    assert_eq!(
        ProcessedCommit::new(
            format!(
                test_commit_with_signature!(),
                static_padding = " ".repeat(4),
                dynamic_padding = "\t".repeat(100)
            )
            .as_bytes()
        )
        .commit(),
        format!(
            test_commit_with_signature!(),
            static_padding = " ".repeat(31),
            dynamic_padding = "\t".repeat(48),
        )
        .into_bytes()
    )
}

#[test]
fn process_merge_commit_with_signature() {
    assert_eq!(
        ProcessedCommit::new(
            format!(
                test_commit_with_signature_and_multiple_parents!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes()
        )
        .commit(),
        format!(
            test_commit_with_signature_and_multiple_parents!(),
            static_padding = " ".repeat(47),
            dynamic_padding = "\t".repeat(48)
        )
        .into_bytes()
    );
}

#[test]
fn processed_commit_with_gpg_stuff_in_message() {
    assert_eq!(
        ProcessedCommit::new(
            format!(
                test_commit_with_gpg_stuff_in_message!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes()
        )
        .commit(),
        format!(
            test_commit_with_gpg_stuff_in_message!(),
            static_padding = " ".repeat(42),
            dynamic_padding = "\t".repeat(48)
        )
        .into_bytes(),
    )
}

#[test]
fn processed_commit_with_gpg_stuff_in_email() {
    assert_eq!(
        ProcessedCommit::new(
            format!(
                test_commit_with_gpg_stuff_in_email!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes()
        )
        .commit(),
        format!(
            test_commit_with_gpg_stuff_in_email!(),
            static_padding = " ".repeat(7),
            dynamic_padding = "\t".repeat(48)
        )
        .into_bytes()
    )
}

#[test]
fn processed_commit_pathological_padding_alignment() {
    assert_eq!(
        ProcessedCommit::new(
            &format!(
                pathological_commit!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .into_bytes()
        )
        .commit(),
        format!(
            pathological_commit!(),
            static_padding = " ".repeat(105),
            dynamic_padding = "\t".repeat(48),
        )
        .into_bytes()
    )
}

#[test]
fn compute_static_padding_length_simple() {
    assert_eq!(ProcessedCommit::compute_static_padding_length(226, 300), 19)
}

#[test]
fn compute_static_padding_length_zero() {
    assert_eq!(ProcessedCommit::compute_static_padding_length(245, 300), 0)
}

#[test]
fn compute_static_padding_length_max() {
    assert_eq!(ProcessedCommit::compute_static_padding_length(246, 300), 63)
}

#[test]
fn compute_static_padding_length_increasing_digit_count() {
    assert_eq!(ProcessedCommit::compute_static_padding_length(920, 980), 28)
}

#[test]
fn compute_static_padding_length_increasing_digit_count_to_power_of_ten_minus_one() {
    assert_eq!(ProcessedCommit::compute_static_padding_length(941, 991), 8)
}

#[test]
fn compute_static_padding_length_increasing_digit_count_to_power_of_ten() {
    assert_eq!(ProcessedCommit::compute_static_padding_length(940, 992), 8)
}

#[test]
fn compute_static_padding_length_solution_overlaps_digit_count_boundary() {
    assert_eq!(ProcessedCommit::compute_static_padding_length(940, 991), 72)
}

#[test]
fn hash_spec_matches_single_half() {
    assert!("1"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x1e1e1e1e; 5]))
}

#[test]
fn hash_spec_matches_single_half_mismatch() {
    assert!(!"1"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x21212121; 5]))
}

#[test]
fn hash_spec_matches_data_without_half() {
    assert!("010203"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x01020304, 0x05060708, 0x090a0b0c, 0x0d0e0f10, 0x11121314]))
}

#[test]
fn hash_spec_matches_matching_data_and_half() {
    assert!("0102034"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x0102034f, 0x05060708, 0x090a0b0c, 0x0d0e0f10, 0x11121314]))
}

#[test]
fn hash_spec_matches_matching_data_mismatching_half() {
    assert!(!"0102035"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x01020304, 0x05060708, 0x090a0b0c, 0x0d0e0f10, 0x11121314]))
}

#[test]
fn hash_spec_matches_mismatching_data_matching_half() {
    assert!(!"0105034"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x0102034f, 0x05060708, 0x090a0b0c, 0x0d0e0f10, 0x11121314]))
}

#[test]
fn parse_hash_spec_three_and_a_half_bytes() {
    assert_eq!(
        "8f1e428".parse(),
        Ok(HashSpec::<Sha1> {
            mask: [0xff_ff_ff_f0, 0, 0, 0, 0],
            data: [0x8f_1e_42_80, 0, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_two_bytes() {
    assert_eq!(
        "8f1e".parse(),
        Ok(HashSpec::<Sha1> {
            mask: [0xff_ff_00_00, 0, 0, 0, 0],
            data: [0x8f_1e_00_00, 0, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_four_bytes() {
    assert_eq!(
        "8f1e428e".parse(),
        Ok(HashSpec::<Sha1> {
            mask: [0xff_ff_ff_ff, 0, 0, 0, 0],
            data: [0x8f_1e_42_8e, 0, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_only_half_byte() {
    assert_eq!(
        "8".parse(),
        Ok(HashSpec::<Sha1> {
            mask: [0xf0_00_00_00, 0, 0, 0, 0],
            data: [0x80_00_00_00, 0, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_multi_word_inexact() {
    assert_eq!(
        "abcdef001234".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0xab_cd_ef_00, 0x12_34_00_00, 0, 0, 0],
            mask: [0xff_ff_ff_ff, 0xff_ff_00_00, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_multi_word_inexact_sha256() {
    assert_eq!(
        "abcdef001234".parse(),
        Ok(HashSpec::<Sha256> {
            data: [0xab_cd_ef_00, 0x12_34_00_00, 0, 0, 0, 0, 0, 0],
            mask: [0xff_ff_ff_ff, 0xff_ff_00_00, 0, 0, 0, 0, 0, 0],
            nibble_classes: [0; 8],
            hex_letter_nibbles: [0; 8],
            positive_digit_nibbles: [0; 8],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_multi_word_exact() {
    assert_eq!(
        "abcdef0012345678".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0xab_cd_ef_00, 0x12_34_56_78, 0, 0, 0],
            mask: [0xff_ff_ff_ff, 0xff_ff_ff_ff, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_empty() {
    assert_eq!(
        "".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0; 5],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_odd_chars() {
    assert_eq!(
        "abcdef5".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0xab_cd_ef_50, 0, 0, 0, 0],
            mask: [0xff_ff_ff_f0, 0, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_capital_letters() {
    assert_eq!(
        "ABCDEFB".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0xab_cd_ef_b0, 0, 0, 0, 0],
            mask: [0xff_ff_ff_f0, 0, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_invalid_even_chars() {
    assert_eq!(
        "abcdgeb".parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::InvalidCharacter('g'))
    )
}

#[test]
fn parse_hash_spec_invalid_odd_char() {
    assert_eq!(
        "abcdefg".parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::InvalidCharacter('g'))
    )
}

#[test]
fn parse_hash_spec_exact_length_match() {
    assert_eq!(
        "1234567812345678123456781234567812345678".parse(),
        Ok(HashSpec::<Sha1> {
            data: [
                0x12_34_56_78,
                0x12_34_56_78,
                0x12_34_56_78,
                0x12_34_56_78,
                0x12_34_56_78
            ],
            mask: [0xff_ff_ff_ff; 5],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_too_long_with_half_byte() {
    assert_eq!(
        "12345678123456781234567812345678123456781".parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::TooLong)
    )
}

#[test]
fn parse_hash_spec_too_long_for_sha1_but_ok_for_sha256() {
    assert_eq!(
        "12345678123456781234567812345678123456781".parse(),
        Ok(HashSpec::<Sha256> {
            data: [
                0x12_34_56_78,
                0x12_34_56_78,
                0x12_34_56_78,
                0x12_34_56_78,
                0x12_34_56_78,
                0x10_00_00_00,
                0,
                0
            ],
            mask: [
                0xff_ff_ff_ff,
                0xff_ff_ff_ff,
                0xff_ff_ff_ff,
                0xff_ff_ff_ff,
                0xff_ff_ff_ff,
                0xf0_00_00_00,
                0,
                0
            ],
            nibble_classes: [0; 8],
            hex_letter_nibbles: [0; 8],
            positive_digit_nibbles: [0; 8],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_too_long_with_half_byte_sha256() {
    assert_eq!(
        "12345678123456781234567812345678123456781234567812345678123456781"
            .parse::<HashSpec<Sha256>>(),
        Err(ParseHashSpecErr::TooLong)
    )
}

#[test]
fn parse_hash_spec_too_many_full_bytes() {
    assert_eq!(
        "123456781234567812345678123456781234567812".parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::TooLong)
    )
}

#[test]
fn parse_hash_spec_trailing_underscore_in_word_sha1() {
    assert_eq!(
        "1234567_1234567_".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0x12345670, 0x12345670, 0, 0, 0],
            mask: [0xfffffff0, 0xfffffff0, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_trailing_underscore_in_word_sha256() {
    assert_eq!(
        "1234567_1234567_".parse(),
        Ok(HashSpec::<Sha256> {
            data: [0x12345670, 0x12345670, 0, 0, 0, 0, 0, 0],
            mask: [0xfffffff0, 0xfffffff0, 0, 0, 0, 0, 0, 0],
            nibble_classes: [0; 8],
            hex_letter_nibbles: [0; 8],
            positive_digit_nibbles: [0; 8],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_leading_underscore_in_word() {
    assert_eq!(
        "_1234567_1234567".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0x01234567, 0x01234567, 0, 0, 0],
            mask: [0x0fffffff, 0x0fffffff, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_mixed_underscores_in_word() {
    assert_eq!(
        "1_2_3_4_5_6_7_8_9_a_b_c_d_e_f_0_f00d".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0x10203040, 0x50607080, 0x90a0b0c0, 0xd0e0f000, 0xf00d0000],
            mask: [0xf0f0f0f0, 0xf0f0f0f0, 0xf0f0f0f0, 0xf0f0f0f0, 0xffff0000],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_all_underscores() {
    assert_eq!(
        "__".parse(),
        Ok(HashSpec::<Sha256> {
            data: [0; 8],
            mask: [0; 8],
            nibble_classes: [0; 8],
            hex_letter_nibbles: [0; 8],
            positive_digit_nibbles: [0; 8],
            has_nibble_classes: false,
        })
    )
}

#[test]
fn parse_hash_spec_decimal_digit_classes() {
    assert_eq!(
        "nnn".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0; 5],
            nibble_classes: [0x88_80_00_00, 0, 0, 0, 0],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: true,
        })
    )
}

#[test]
fn parse_hash_spec_mixed_class_and_exact_nibbles() {
    assert_eq!(
        "1n_x".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0x10_00_00_00, 0, 0, 0, 0],
            mask: [0xf0_00_00_00, 0, 0, 0, 0],
            nibble_classes: [0x08_08_00_00, 0, 0, 0, 0],
            hex_letter_nibbles: [0x00_08_00_00, 0, 0, 0, 0],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: true,
        })
    )
}

#[test]
fn parse_hash_spec_capital_class_letters() {
    assert_eq!(
        "xN".parse(),
        Ok(HashSpec::<Sha256> {
            data: [0; 8],
            mask: [0; 8],
            nibble_classes: [0x88_00_00_00, 0, 0, 0, 0, 0, 0, 0],
            hex_letter_nibbles: [0x80_00_00_00, 0, 0, 0, 0, 0, 0, 0],
            positive_digit_nibbles: [0; 8],
            has_nibble_classes: true,
        })
    )
}

#[test]
fn parse_hash_spec_invalid_class_like_chars() {
    // Only lowercase and uppercase 'n'/'o'/'p'/'x' are allowed as class placeholders
    assert_eq!(
        "abcdeg".parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::InvalidCharacter('g'))
    )
}

#[test]
fn hash_spec_matches_decimal_digit_nibble() {
    assert!("n"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x91234567, 0, 0, 0, 0]))
}

#[test]
fn hash_spec_matches_decimal_digit_nibble_mismatch() {
    // 'a' is a hex character but not a decimal digit
    assert!(!"n"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0xa1234567, 0, 0, 0, 0]))
}

#[test]
fn hash_spec_matches_hex_letter_nibble() {
    assert!("x"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0xc1234567, 0, 0, 0, 0]))
}

#[test]
fn hash_spec_matches_hex_letter_nibble_mismatch() {
    // '8' and '9' are hex characters but not hex letters
    assert!(!"x"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x81234567, 0, 0, 0, 0]));
    assert!(!"x"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x91234567, 0, 0, 0, 0]))
}

#[test]
fn hash_spec_matches_mixed_exact_and_class_nibbles() {
    assert!("f8x"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0xf8ab1234, 0, 0, 0, 0]));
    // The nibble constrained to 'x' is a digit
    assert!(!"f8x"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0xf89b1234, 0, 0, 0, 0]));
    // One of the exact nibbles doesn't match
    assert!(!"f8x"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0xf7ab1234, 0, 0, 0, 0]))
}

#[test]
fn hash_spec_matches_class_constraints_across_full_word() {
    assert!("nnnnnnnx"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x1234567a, 0, 0, 0, 0]));
    // The nibble constrained to 'x' is a digit
    assert!(!"nnnnnnnx"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x12345678, 0, 0, 0, 0]))
}

#[test]
fn hash_spec_matches_class_constraints_in_second_word() {
    assert!("nnnnnnnnnnnnnnnx"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x12345678, 0x0000000e, 0, 0, 0]));
    // The nibble constrained to 'x' is a digit
    assert!(!"nnnnnnnnnnnnnnnx"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x12345678, 0x00000009, 0, 0, 0]))
}

#[test]
fn search_success_with_nibble_classes_in_spec() {
    let found_commit = HashSearchWorker::<Sha1>::new(
        format!(
            test_commit_without_signature!(),
            static_padding = "",
            dynamic_padding = ""
        )
        .as_bytes(),
        "nnnnnx".parse().unwrap(),
    )
    .with_capped_search_space(1 << 20)
    .search()
    .unwrap();

    let hash = found_commit.hex_hash();
    assert!(
        hash.as_bytes()[..5].iter().all(|&byte| byte.is_ascii_digit())
            && matches!(hash.as_bytes()[5], b'a'..=b'f'),
        "found commit with hash {}, which doesn't match the 'nnnnnx' spec",
        hash
    );
    assert_eq!(GitCommit::<Sha1>::new(found_commit.object()).hex_hash(), hash);
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_with_nibble_classes_gpu_cpu_parity() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e42nx".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e42nx".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_with_nibble_classes_gpu_cpu_parity_sha256() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635x".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635x".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}

#[test]
fn parse_hash_spec_positive_digit_classes() {
    assert_eq!(
        "ppp".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0; 5],
            nibble_classes: [0x88_80_00_00, 0, 0, 0, 0],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0x88_80_00_00, 0, 0, 0, 0],
            has_nibble_classes: true,
        })
    )
}

#[test]
fn parse_hash_spec_all_three_classes() {
    assert_eq!(
        "npx".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0; 5],
            nibble_classes: [0x88_80_00_00, 0, 0, 0, 0],
            hex_letter_nibbles: [0x00_80_00_00, 0, 0, 0, 0],
            positive_digit_nibbles: [0x08_00_00_00, 0, 0, 0, 0],
            has_nibble_classes: true,
        })
    )
}

#[test]
fn hash_spec_matches_positive_digit_nibble() {
    assert!("p"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x91234567, 0, 0, 0, 0]));
    assert!("p"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x11234567, 0, 0, 0, 0]))
}

#[test]
fn hash_spec_matches_positive_digit_nibble_mismatch() {
    // 0 and 'a' are not positive decimal digits
    assert!(!"p"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x01234567, 0, 0, 0, 0]));
    assert!(!"p"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0xa1234567, 0, 0, 0, 0]))
}

#[test]
fn hash_spec_matches_combined_digit_classes() {
    // Nibble 0 is any decimal digit; nibble 1 is a positive digit
    assert!("np"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x12000000, 0, 0, 0, 0]));
    // Nibble 1 is 0, which isn't a positive digit
    assert!(!"np"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x00000000, 0, 0, 0, 0]));
    // Nibble 1 is 'a', which isn't a positive digit
    assert!(!"np"
        .parse::<HashSpec<Sha1>>()
        .unwrap()
        .matches(&[0x9a000000, 0, 0, 0, 0]))
}

#[test]
fn search_success_with_positive_digit_in_spec() {
    let found_commit = HashSearchWorker::<Sha1>::new(
        format!(
            test_commit_without_signature!(),
            static_padding = "",
            dynamic_padding = ""
        )
        .as_bytes(),
        "pnnnnx".parse().unwrap(),
    )
    .with_capped_search_space(1 << 20)
    .search()
    .unwrap();

    let hash = found_commit.hex_hash();
    assert!(
        matches!(hash.as_bytes()[0], b'1'..=b'9')
            && hash.as_bytes()[1..5].iter().all(|&byte| byte.is_ascii_digit())
            && matches!(hash.as_bytes()[5], b'a'..=b'f'),
        "found commit with hash {}, which doesn't match the 'pnnnnx' spec",
        hash
    );
    assert_eq!(GitCommit::<Sha1>::new(found_commit.object()).hex_hash(), hash);
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_with_positive_digit_gpu_cpu_parity() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e42px".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e42px".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_with_positive_digit_gpu_cpu_parity_sha256() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635px".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84635px".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}

#[test]
fn parse_hash_spec_repeat_pepn_sha1() {
    let parsed: HashSpec<Sha1> = "pepn+".parse().unwrap();
    assert_eq!(
        parsed,
        HashSpec::<Sha1> {
            data: [0x0e_00_00_00, 0, 0, 0, 0],
            mask: [0x0f_00_00_00, 0, 0, 0, 0],
            nibble_classes: [
                0x80_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
            ],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0x80_80_00_00, 0, 0, 0, 0],
            has_nibble_classes: true,
        }
    );
    assert_eq!(
        parsed,
        format!("pep{}", "n".repeat(37))
            .parse::<HashSpec<Sha1>>()
            .unwrap()
    );
}

#[test]
fn parse_hash_spec_repeat_pepn_sha256() {
    let parsed: HashSpec<Sha256> = "pepn+".parse().unwrap();
    assert_eq!(
        parsed,
        HashSpec::<Sha256> {
            data: [0x0e_00_00_00, 0, 0, 0, 0, 0, 0, 0],
            mask: [0x0f_00_00_00, 0, 0, 0, 0, 0, 0, 0],
            nibble_classes: [
                0x80_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
            ],
            hex_letter_nibbles: [0; 8],
            positive_digit_nibbles: [0x80_80_00_00, 0, 0, 0, 0, 0, 0, 0],
            has_nibble_classes: true,
        }
    );
    assert_eq!(
        parsed,
        format!("pep{}", "n".repeat(61))
            .parse::<HashSpec<Sha256>>()
            .unwrap()
    );
}

#[test]
fn parse_hash_spec_repeat_hex_digits() {
    assert_eq!(
        "0+".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0xff_ff_ff_ff; 5],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    );
    assert_eq!(
        "1A+".parse(),
        Ok(HashSpec::<Sha1> {
            data: [
                0x1a_aa_aa_aa,
                0xaa_aa_aa_aa,
                0xaa_aa_aa_aa,
                0xaa_aa_aa_aa,
                0xaa_aa_aa_aa,
            ],
            mask: [0xff_ff_ff_ff; 5],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    );
    assert_eq!(
        "f+".parse(),
        Ok(HashSpec::<Sha256> {
            data: [0xff_ff_ff_ff; 8],
            mask: [0xff_ff_ff_ff; 8],
            nibble_classes: [0; 8],
            hex_letter_nibbles: [0; 8],
            positive_digit_nibbles: [0; 8],
            has_nibble_classes: false,
        })
    );
}

#[test]
fn parse_hash_spec_repeat_underscore() {
    assert_eq!("_+".parse::<HashSpec<Sha1>>(), "".parse());
    assert_eq!("_+".parse::<HashSpec<Sha256>>(), "".parse());
    assert_eq!("1_+".parse::<HashSpec<Sha1>>(), "1".parse());
}

#[test]
fn parse_hash_spec_repeat_nibble_classes() {
    assert_eq!(
        "n+".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0; 5],
            nibble_classes: [0x88_88_88_88; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: true,
        })
    );
    assert_eq!("N+".parse::<HashSpec<Sha1>>(), "n+".parse());
    assert_eq!(
        "x+".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0; 5],
            nibble_classes: [0x88_88_88_88; 5],
            hex_letter_nibbles: [0x88_88_88_88; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: true,
        })
    );
    assert_eq!("X+".parse::<HashSpec<Sha1>>(), "x+".parse());
    assert_eq!(
        "p+".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0; 5],
            nibble_classes: [0x88_88_88_88; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0x88_88_88_88; 5],
            has_nibble_classes: true,
        })
    );
    assert_eq!("P+".parse::<HashSpec<Sha1>>(), "p+".parse());
}

#[test]
fn parse_hash_spec_repeat_suffix_sha1() {
    let parsed: HashSpec<Sha1> = "_+0000".parse().unwrap();
    assert_eq!(
        parsed,
        HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0, 0, 0, 0, 0x00_00_ff_ff],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        }
    );
    assert_eq!(
        parsed,
        format!("{}0000", "_".repeat(36))
            .parse::<HashSpec<Sha1>>()
            .unwrap()
    );
}

#[test]
fn parse_hash_spec_repeat_suffix_sha256() {
    let parsed: HashSpec<Sha256> = "_+0000".parse().unwrap();
    assert_eq!(
        parsed,
        HashSpec::<Sha256> {
            data: [0; 8],
            mask: [0, 0, 0, 0, 0, 0, 0, 0x00_00_ff_ff],
            nibble_classes: [0; 8],
            hex_letter_nibbles: [0; 8],
            positive_digit_nibbles: [0; 8],
            has_nibble_classes: false,
        }
    );
    assert_eq!(
        parsed,
        format!("{}0000", "_".repeat(60))
            .parse::<HashSpec<Sha256>>()
            .unwrap()
    );
}

#[test]
fn parse_hash_spec_repeat_prefix_and_suffix() {
    assert_eq!(
        "dead_+beef".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0xde_ad_00_00, 0, 0, 0, 0x00_00_be_ef],
            mask: [0xff_ff_00_00, 0, 0, 0, 0x00_00_ff_ff],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    );
    assert_eq!(
        "dead_+beef".parse(),
        Ok(HashSpec::<Sha256> {
            data: [0xde_ad_00_00, 0, 0, 0, 0, 0, 0, 0x00_00_be_ef],
            mask: [0xff_ff_00_00, 0, 0, 0, 0, 0, 0, 0x00_00_ff_ff],
            nibble_classes: [0; 8],
            hex_letter_nibbles: [0; 8],
            positive_digit_nibbles: [0; 8],
            has_nibble_classes: false,
        })
    );
    assert_eq!(
        "0+1".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0, 0, 0, 0, 0x00_00_00_01],
            mask: [0xff_ff_ff_ff; 5],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    );
    assert_eq!(
        "pepn+0".parse::<HashSpec<Sha1>>(),
        format!("pep{}0", "n".repeat(36)).parse()
    );
}

#[test]
fn parse_hash_spec_repeat_exact_length() {
    // 39 symbols + '+' fills the final two nibbles of a SHA1 hash with the 39th symbol
    assert_eq!(
        format!("{}n+", "0".repeat(38)).parse::<HashSpec<Sha1>>(),
        format!("{}nn", "0".repeat(38)).parse()
    );
    // 40 symbols + '+' fills the final nibble of a SHA1 hash (0 extra copies needed)
    assert_eq!(
        format!("{}n+", "0".repeat(39)).parse::<HashSpec<Sha1>>(),
        format!("{}n", "0".repeat(39)).parse()
    );
    // 40 explicit symbols with '+' in the middle (0 extra copies needed)
    assert_eq!(
        format!("{}_+0", "0".repeat(38)).parse::<HashSpec<Sha1>>(),
        format!("{}_0", "0".repeat(38)).parse()
    );
    // 64 symbols + '+' fills the final nibble of a SHA256 hash
    assert_eq!(
        format!("{}n+", "0".repeat(63)).parse::<HashSpec<Sha256>>(),
        format!("{}n", "0".repeat(63)).parse()
    );
}

#[test]
fn parse_hash_spec_repeat_too_long() {
    let forty_one_symbols = format!("{}n+", "0".repeat(40));
    assert_eq!(
        forty_one_symbols.parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::TooLong)
    );
    assert_eq!(
        forty_one_symbols.parse::<HashSpec<Sha256>>(),
        format!("{}{}", "0".repeat(40), "n".repeat(24)).parse()
    );
    let forty_one_with_suffix = format!("{}_+0000", "0".repeat(36));
    assert_eq!(
        forty_one_with_suffix.parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::TooLong)
    );
    assert_eq!(
        forty_one_with_suffix.parse::<HashSpec<Sha256>>(),
        format!("{}{}0000", "0".repeat(36), "_".repeat(24)).parse()
    );
    assert_eq!(
        format!("{}n+", "0".repeat(64)).parse::<HashSpec<Sha256>>(),
        Err(ParseHashSpecErr::TooLong)
    );
}

#[test]
fn parse_hash_spec_invalid_repeat() {
    for invalid in [
        "+",
        "++",
        "0++",
        "+0",
        "+0000",
        "0+n+",
        "0+1+2",
        "_+0+_+",
        &format!("{}++", "0".repeat(40)),
    ] {
        assert_eq!(
            invalid.parse::<HashSpec<Sha1>>(),
            Err(ParseHashSpecErr::InvalidRepeat),
            "expected InvalidRepeat for {:?}",
            invalid
        );
    }
    assert_eq!(
        "g+".parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::InvalidCharacter('g'))
    );
    assert_eq!(
        "0g+".parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::InvalidCharacter('g'))
    );
    assert_eq!(
        "_+00g0".parse::<HashSpec<Sha1>>(),
        Err(ParseHashSpecErr::InvalidCharacter('g'))
    );
}

#[test]
fn hash_spec_matches_repeat_pepn_sha1() {
    let spec: HashSpec<Sha1> = "pepn+".parse().unwrap();
    assert!(spec.matches(&[0x1e200000, 0x12345678, 0x90123456, 0x78901234, 0x56789012]));
    // First nibble is 0, not a positive digit
    assert!(!spec.matches(&[0x0e200000, 0x12345678, 0x90123456, 0x78901234, 0x56789012]));
    // Second nibble is not 'e'
    assert!(!spec.matches(&[0x1f200000, 0x12345678, 0x90123456, 0x78901234, 0x56789012]));
    // Third nibble is 0, not a positive digit
    assert!(!spec.matches(&[0x1e000000, 0x12345678, 0x90123456, 0x78901234, 0x56789012]));
    // A middle nibble is a hex letter
    assert!(!spec.matches(&[0x1e200000, 0x12345678, 0x9012a456, 0x78901234, 0x56789012]));
    // The final nibble is a hex letter
    assert!(!spec.matches(&[0x1e200000, 0x12345678, 0x90123456, 0x78901234, 0x5678901f]));
}

#[test]
fn hash_spec_matches_repeat_pepn_sha256() {
    let spec: HashSpec<Sha256> = "pepn+".parse().unwrap();
    assert!(spec.matches(&[
        0x9e100000, 0x12345678, 0x90123456, 0x78901234, 0x56789012, 0x34567890, 0x12345678,
        0x90123456
    ]));
    // Final nibble of SHA256 hash is a hex letter
    assert!(!spec.matches(&[
        0x9e100000, 0x12345678, 0x90123456, 0x78901234, 0x56789012, 0x34567890, 0x12345678,
        0x9012345a
    ]));
}

#[test]
fn hash_spec_matches_repeat_hex_digit() {
    let spec: HashSpec<Sha1> = "0+".parse().unwrap();
    assert!(spec.matches(&[0; 5]));
    assert!(!spec.matches(&[0, 0, 0, 0, 1]));
}

#[test]
fn hash_spec_matches_repeat_suffix() {
    let spec: HashSpec<Sha1> = "_+0000".parse().unwrap();
    assert!(spec.matches(&[0xdeadbeef, 0x12345678, 0xabcdef01, 0x23456789, 0xabcd0000]));
    assert!(!spec.matches(&[0xdeadbeef, 0x12345678, 0xabcdef01, 0x23456789, 0xabcd0001]));
    assert!(!spec.matches(&[0xdeadbeef, 0x12345678, 0xabcdef01, 0x23456789, 0xabcd1000]));

    let both: HashSpec<Sha1> = "dead_+beef".parse().unwrap();
    assert!(both.matches(&[0xdead1234, 0x56789abc, 0xdef01234, 0x56789abc, 0x1234beef]));
    assert!(!both.matches(&[0xdeae1234, 0x56789abc, 0xdef01234, 0x56789abc, 0x1234beef]));
    assert!(!both.matches(&[0xdead1234, 0x56789abc, 0xdef01234, 0x56789abc, 0x1234beee]));
}

#[test]
fn search_success_with_repeat_in_spec() {
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428ec25b1ea88389165eeb3fbdffbf7cp+".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "  \t                                             "
            )
            .into_bytes(),
            hash: [0x8f1e428e, 0xc25b1ea8, 0x8389165e, 0xeb3fbdff, 0xbf7c3267]
        })
    );
}

#[test]
fn search_success_with_suffix_repeat_in_spec() {
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "_+bf7c3267".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "  \t                                             "
            )
            .into_bytes(),
            hash: [0x8f1e428e, 0xc25b1ea8, 0x8389165e, 0xeb3fbdff, 0xbf7c3267]
        })
    );
    assert_eq!(
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "_+0076f9f6".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "      \t                                         "
            )
            .into_bytes(),
            hash: [
                0x8d84635e, 0x3c969997, 0x8993a0b2, 0x7b144cd1, 0x97abdfdc, 0x88223259, 0x116651b4,
                0x0076f9f6
            ]
        })
    );
}

#[test]
fn parse_hash_spec_octal_digits() {
    assert_eq!(
        "ooo".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0x88_80_00_00, 0, 0, 0, 0],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    );
    assert_eq!("OOO".parse::<HashSpec<Sha1>>(), "ooo".parse());
}

#[test]
fn parse_hash_spec_octal_mixed_with_exact_and_classes() {
    assert_eq!(
        "1o_OnpxO".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0x10_00_00_00, 0, 0, 0, 0],
            mask: [0xf8_08_00_08, 0, 0, 0, 0],
            nibble_classes: [0x00_00_88_80, 0, 0, 0, 0],
            hex_letter_nibbles: [0x00_00_00_80, 0, 0, 0, 0],
            positive_digit_nibbles: [0x00_00_08_00, 0, 0, 0, 0],
            has_nibble_classes: true,
        })
    );
}

#[test]
fn parse_hash_spec_repeat_octal() {
    assert_eq!(
        "o+".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0x88_88_88_88; 5],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    );
    assert_eq!("O+".parse::<HashSpec<Sha1>>(), "o+".parse());
    assert_eq!(
        "0o+".parse(),
        Ok(HashSpec::<Sha256> {
            data: [0; 8],
            mask: [
                0xf8_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
                0x88_88_88_88,
            ],
            nibble_classes: [0; 8],
            hex_letter_nibbles: [0; 8],
            positive_digit_nibbles: [0; 8],
            has_nibble_classes: false,
        })
    );
    assert_eq!(
        "_+ooo".parse(),
        Ok(HashSpec::<Sha1> {
            data: [0; 5],
            mask: [0, 0, 0, 0, 0x00_00_08_88],
            nibble_classes: [0; 5],
            hex_letter_nibbles: [0; 5],
            positive_digit_nibbles: [0; 5],
            has_nibble_classes: false,
        })
    );
}

#[test]
fn hash_spec_matches_octal_nibble() {
    for nibble_pos in 0..8 {
        let spec: HashSpec<Sha1> = format!("{}o", "_".repeat(nibble_pos)).parse().unwrap();
        let shift = (7 - nibble_pos) * 4;
        for nibble in 0u32..16 {
            let word = !(0xfu32 << shift) | (nibble << shift);
            assert_eq!(
                spec.matches(&[word, 0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0xffff_ffff]),
                nibble < 8,
                "nibble {:#x} at position {}",
                nibble,
                nibble_pos
            );
        }
    }
}

#[test]
fn hash_spec_matches_octal_repeat_and_combined() {
    let octal_sha1: HashSpec<Sha1> = "0o+".parse().unwrap();
    assert!(octal_sha1.matches(&[0x01234567, 0x76543210, 0x00000000, 0x77777777, 0x01234567]));
    assert!(!octal_sha1.matches(&[0x11234567, 0x76543210, 0x00000000, 0x77777777, 0x01234567]));
    assert!(!octal_sha1.matches(&[0x01234567, 0x76543210, 0x00080000, 0x77777777, 0x01234567]));
    assert!(!octal_sha1.matches(&[0x01234567, 0x76543210, 0x00000000, 0x77777777, 0x01234568]));
    assert!(!octal_sha1.matches(&[0x01234567, 0x76543210, 0x00000000, 0x77777777, 0x0123456f]));

    let octal_sha256: HashSpec<Sha256> = "0o+".parse().unwrap();
    assert!(octal_sha256.matches(&[0x01234567; 8]));
    assert!(!octal_sha256.matches(&[
        0x01234567, 0x01234567, 0x01234567, 0x01234567, 0x01234567, 0x01234567, 0x01234567,
        0x01234569,
    ]));

    let mixed: HashSpec<Sha1> = "1o_npx".parse().unwrap();
    assert!(mixed.matches(&[0x10f01a00, 0, 0, 0, 0]));
    assert!(mixed.matches(&[0x17f99f00, 0, 0, 0, 0]));
    assert!(!mixed.matches(&[0x18f01a00, 0, 0, 0, 0]));
    assert!(!mixed.matches(&[0x1af01a00, 0, 0, 0, 0]));
    assert!(!mixed.matches(&[0x17fa1a00, 0, 0, 0, 0]));
}

#[cfg(feature = "opencl")]
#[test]
fn estimated_attempts_needed_octal() {
    assert_eq!(
        "o".parse::<HashSpec<Sha1>>()
            .unwrap()
            .estimated_attempts_needed(),
        2
    );
    assert_eq!(
        "ooo"
            .parse::<HashSpec<Sha1>>()
            .unwrap()
            .estimated_attempts_needed(),
        8
    );
    assert_eq!(
        "0o".parse::<HashSpec<Sha1>>()
            .unwrap()
            .estimated_attempts_needed(),
        32
    );
    assert_eq!(
        "o+".parse::<HashSpec<Sha1>>()
            .unwrap()
            .estimated_attempts_needed(),
        1 << 40
    );
    assert_eq!(
        "o+".parse::<HashSpec<Sha256>>()
            .unwrap()
            .estimated_attempts_needed(),
        u64::MAX
    );
}

#[test]
fn search_success_with_octal_in_spec() {
    let found_commit = HashSearchWorker::<Sha1>::new(
        format!(
            test_commit_without_signature!(),
            static_padding = "",
            dynamic_padding = ""
        )
        .as_bytes(),
        "0oooooo".parse().unwrap(),
    )
    .with_capped_search_space(1 << 20)
    .search()
    .unwrap();

    let hash = found_commit.hex_hash();
    assert!(
        hash.as_bytes()[0] == b'0'
            && hash.as_bytes()[1..7]
                .iter()
                .all(|&byte| matches!(byte, b'0'..=b'7')),
        "found commit with hash {}, which doesn't match the '0oooooo' spec",
        hash
    );
    assert_eq!(
        GitCommit::<Sha1>::new(found_commit.object()).hex_hash(),
        hash
    );

    let mixed_commit = HashSearchWorker::<Sha1>::new(
        format!(
            test_commit_without_signature!(),
            static_padding = "",
            dynamic_padding = ""
        )
        .as_bytes(),
        "opnxo".parse().unwrap(),
    )
    .with_capped_search_space(1 << 20)
    .search()
    .unwrap();

    let mixed_hash = mixed_commit.hex_hash();
    let bytes = mixed_hash.as_bytes();
    assert!(
        matches!(bytes[0], b'0'..=b'7')
            && matches!(bytes[1], b'1'..=b'9')
            && bytes[2].is_ascii_digit()
            && matches!(bytes[3], b'a'..=b'f')
            && matches!(bytes[4], b'0'..=b'7'),
        "found commit with hash {}, which doesn't match the 'opnxo' spec",
        mixed_hash
    );
    assert_eq!(
        GitCommit::<Sha1>::new(mixed_commit.object()).hex_hash(),
        mixed_hash
    );
}

#[test]
fn search_success_with_octal_known_commits() {
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1e428ec25b1ea88389165eeb3fbdffbf7co+".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "  \t                                             "
            )
            .into_bytes(),
            hash: [0x8f1e428e, 0xc25b1ea8, 0x8389165e, 0xeb3fbdff, 0xbf7c3267]
        })
    );
    assert_eq!(
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84oo5eo".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search(),
        Some(GitCommit {
            object: format!(
                test_commit_without_signature!(),
                static_padding = " ".repeat(61),
                dynamic_padding = "      \t                                         "
            )
            .into_bytes(),
            hash: [
                0x8d84635e, 0x3c969997, 0x8993a0b2, 0x7b144cd1, 0x97abdfdc, 0x88223259, 0x116651b4,
                0x0076f9f6
            ]
        })
    );
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_with_octal_gpu_cpu_parity() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1eoo8e".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha1>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8f1eoo8e".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}

#[cfg(feature = "opencl")]
#[test]
fn search_success_with_octal_gpu_cpu_parity_sha256() {
    assert!(
        HashSearchWorker::<Sha1>::gpus_available(),
        "\
            Cannot run test because no GPUs are available. Consider using \
            `cargo test --no-default-features` to ignore tests that require GPUs."
    );
    assert_eq!(
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84oo5eo".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_cpus(),
        HashSearchWorker::<Sha256>::new(
            format!(
                test_commit_without_signature!(),
                static_padding = "",
                dynamic_padding = ""
            )
            .as_bytes(),
            "8d84oo5eo".parse().unwrap(),
        )
        .with_capped_search_space(100)
        .search_with_gpu()
        .unwrap()
    )
}
