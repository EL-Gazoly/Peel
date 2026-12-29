#[path = "common/server.rs"]
mod server;

use peel_core::{
    opgg::Opgg,
    sites::{Robots, Site, Wanted, READERS},
    stats::{Data, Query, SiteBuild},
};

#[test]
fn rules_for_everyone_apply_and_rules_for_other_robots_do_not() {
    let robots = Robots::parse(
        "User-agent: ClaudeBot\nUser-agent: anthropic-ai\nDisallow: /\n\n\
         User-agent: * # everyone else\nDisallow: /private\nAllow: /private/open\n",
    );
    assert!(robots.allows("/lol/champions/jinx/build"));
    assert!(!robots.allows("/private/page"));
    assert!(robots.allows("/private/open/page"), "the longest rule wins");
}

#[test]
fn rules_naming_peel_replace_the_ones_for_everyone() {
    let robots = Robots::parse("User-agent: *\nAllow: /\n\nUser-Agent: peel\nDisallow: /\n");
    assert!(!robots.allows("/anything"));
}

#[test]
fn wildcards_and_ends_are_read() {
    let robots =
        Robots::parse("User-agent: *\nDisallow: /*?sort=\nDisallow: /*.json$\nDisallow:\n");
    assert!(!robots.allows("/list?sort=up"));
    assert!(!robots.allows("/a/b.json"));
    assert!(robots.allows("/a/b.json.html"));
    assert!(robots.allows("/"));
}

const OPEN: &str = "User-agent: *\nDisallow: /private\n";

async fn site(robots: (u16, &'static str), page: (u16, &'static str)) -> server::Server {
    server::Server::start(move |r| {
        let (status, body) = if r.path == "/robots.txt" {
            robots
        } else {
            page
        };
        (status, body.as_bytes().to_vec())
    })
    .await
}

#[tokio::test]
async fn a_page_is_read_under_peels_own_name_and_the_rules_are_asked_for_once() {
    let server = site((200, OPEN), (200, "hello")).await;
    let site = Site::new(&server.url);
    assert_eq!(site.page("/a").await.unwrap(), "hello");
    assert_eq!(site.page("/b").await.unwrap(), "hello");
    let seen = server.seen();
    assert_eq!(
        seen.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
        ["/robots.txt", "/a", "/b"]
    );
    assert!(seen.iter().all(|r| r.headers.contains("user-agent: peel/")));
}

#[tokio::test]
async fn a_forbidden_page_is_never_asked_for() {
    let server = site((200, OPEN), (200, "hello")).await;
    assert!(Site::new(&server.url).page("/private/a").await.is_err());
    assert_eq!(server.seen().len(), 1);
}

#[tokio::test]
async fn unreadable_rules_mean_no_and_missing_rules_mean_yes() {
    let down = site((503, ""), (200, "hello")).await;
    assert!(Site::new(&down.url).page("/a").await.is_err());
    assert_eq!(down.seen().len(), 1);
    let none = site((404, ""), (200, "hello")).await;
    assert!(Site::new(&none.url).page("/a").await.is_ok());
}

#[tokio::test]
async fn a_site_that_refuses_is_dropped_for_the_session() {
    let server = site((200, OPEN), (403, "Just a moment...")).await;
    let site = Site::new(&server.url);
    assert!(site.page("/a").await.is_err());
    assert!(site.page("/b").await.is_err());
    assert_eq!(
        server.seen().len(),
        2,
        "robots.txt and one page, then nothing"
    );
}

const UGG: &str = include_str!("fixtures/ugg.html");
const SKILL_CAPPED: &str = include_str!("fixtures/skill-capped.html");

fn jinx() -> Wanted {
    Wanted {
        key: "jinx".into(),
        champion_id: 222,
        position: "adc".into(),
        patch: "16.24".into(),
    }
}

fn read(site: &str, page: &str, wanted: &Wanted) -> Option<SiteBuild> {
    let reader = READERS.iter().find(|r| r.name == site).unwrap();
    (reader.read)(page, wanted)
}

#[test]
fn a_ugg_page_gives_its_runes_core_and_later_items_with_their_games() {
    let build = read("U.GG", UGG, &jinx()).unwrap();
    assert_eq!(build.core, [2523, 3006, 3085]);
    assert_eq!(build.lists.len(), 4);
    let top = &build.lists[1][0];
    assert_eq!((top.id, top.games, top.wins), (3036, 49635, 30641));
    let page = build.page.unwrap();
    assert_eq!(page.trees, [8000, 8300]);
    assert_eq!(page.runes, [8008, 8009, 8017, 8313, 8321, 9103]);
    assert_eq!((page.shards, page.spells), ([5005, 5008, 5011], [4, 21]));
    assert_eq!((page.games, page.wins), (97223, 49391));
}

#[test]
fn a_page_for_another_champion_role_or_patch_is_not_used() {
    let other = |change: fn(&mut Wanted)| {
        let mut wanted = jinx();
        change(&mut wanted);
        wanted
    };
    for (site, page) in [("U.GG", UGG), ("Skill Capped", SKILL_CAPPED)] {
        assert!(read(site, page, &jinx()).is_some());
        assert!(read(site, page, &other(|w| w.position = "mid".into())).is_none());
        assert!(read(site, page, &other(|w| w.patch = "16.2".into())).is_none());
        assert!(read(site, "<html>Something else</html>", &jinx()).is_none());
    }
    assert!(read("U.GG", UGG, &other(|w| w.champion_id = 22)).is_none());
    assert!(read(
        "Skill Capped",
        SKILL_CAPPED,
        &other(|w| w.key = "ashe".into())
    )
    .is_none());
}

#[test]
fn a_skill_capped_page_gives_items_and_games_and_what_was_picked_by_hand() {
    let build = read("Skill Capped", SKILL_CAPPED, &jinx()).unwrap();
    assert_eq!(build.core, [2523, 3006, 3085]);
    assert_eq!(build.lists.len(), 3);
    let fifth = &build.lists[1];
    assert_eq!(
        (fifth[0].id, fifth[0].games, fifth[0].wins),
        (3036, 30274, 18770)
    );
    assert_eq!((fifth[2].id, fifth[2].games), (3109, 0), "picked by hand");
    assert_eq!(fifth.len(), 3, "pictures without numbers are not options");
    assert!(build.page.is_none());
}

#[tokio::test]
async fn a_site_is_read_once_for_the_patch() {
    let server = site((200, OPEN), (200, UGG)).await;
    let dir = server::temp_dir("sites");
    let query = Query::SiteBuild {
        site: "U.GG".into(),
        champion: "Jinx".into(),
        wanted: jinx(),
    };
    for _ in 0..2 {
        let stats = Opgg::new("http://127.0.0.1:1", Some(dir.clone()))
            .reading(&[("U.GG", server.url.clone())]);
        assert!(matches!(stats.fetch(&query).await.data, Data::Site(_)));
    }
    let paths: Vec<String> = server.seen().into_iter().map(|r| r.path).collect();
    assert_eq!(paths, ["/robots.txt", "/lol/champions/jinx/build"]);

    let none = Opgg::new("http://127.0.0.1:1", None).fetch(&query).await;
    assert!(matches!(none.data, Data::Missing(_)), "a dropped site");
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn a_site_that_refuses_to_show_its_rules_is_not_read() {
    for status in [401, 403, 429] {
        let server = site((status, "Just a moment..."), (200, "hello")).await;
        assert!(Site::new(&server.url).page("/a").await.is_err(), "{status}");
        assert_eq!(server.seen().len(), 1, "{status}: only the rules");
    }
}
