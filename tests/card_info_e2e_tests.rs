#[tokio::test]
async fn it_get_by_name_single() {
    let client = ygo_api::Client::builder()
        .build()
        .expect("Failed to create client");

    let request = ygo_api::card_info::Request::builder()
        .name("Dark Magician")
        .build();

    let res = client.get(request).await.expect("Failed to perform get");

    assert_eq!(res.data.len(), 1);

    let card = &res.data[0];

    assert_eq!(card.id, 46986414);
    assert_eq!(card.name, "Dark Magician");
    assert_eq!(card.card_type, ygo_api::card_info::Type::NormalMonster);
    assert_eq!(card.frame_type, "normal");
    assert_eq!(
        card.desc,
        "''The ultimate wizard in terms of attack and defense.''"
    );
    assert_eq!(
        card.ygoprodeck_url,
        "https://ygoprodeck.com/card/dark-magician-4003"
    );

    assert!(card.card_images.len() > 0);
    for img in &card.card_images {
        assert!(!img.url.is_empty());
        assert!(!img.url_small.is_empty());
        assert!(!img.url_cropped.is_empty());
    }

    assert!(card.misc_info.is_none());
}

#[tokio::test]
async fn it_get_by_name_multiple() {
    let client = ygo_api::Client::builder()
        .build()
        .expect("Failed to create client");

    let request = ygo_api::card_info::Request::builder()
        .name("Mystical Space Typhoon|Cupsy★Yummy Way")
        .build();

    let res = client.get(request).await.expect("Failed to perform get");

    assert_eq!(res.data.len(), 2);

    assert!(res.data.iter().any(|card| {
        card.id == 5318639
            && card.name == "Mystical Space Typhoon"
            && card.card_type == ygo_api::card_info::Type::SpellCard
            && card.frame_type == "spell"
            && card.race == Some(ygo_api::card_info::Race::QuickPlay)
    }));

    assert!(res.data.iter().any(|card| {
        card.id == 31603289
            && card.name == "Cupsy★Yummy Way"
            && card.card_type == ygo_api::card_info::Type::SynchroTunerMonster
            && card.frame_type == "synchro"
            && card.race == Some(ygo_api::card_info::Race::Beast)
    }));
}

#[tokio::test]
async fn it_get_by_fname_multiple() {
    let client = ygo_api::Client::builder()
        .build()
        .expect("Failed to create client");

    let request = ygo_api::card_info::Request::builder()
        .fname("yummy")
        .build();

    let res = client.get(request).await.expect("Failed to perform get");

    assert!(res.data.len() > 1);
}

#[tokio::test]
async fn it_get_by_id() {
    let client = ygo_api::Client::builder()
        .build()
        .expect("Failed to create client");

    let request = ygo_api::card_info::Request::builder().id(41999284).build();

    let res = client.get(request).await.expect("Failed to perform get");

    assert_eq!(res.data.len(), 1);

    let card = &res.data[0];

    assert_eq!(card.id, 41999284);
    assert_eq!(card.name, "Linkuriboh");
    assert_eq!(card.card_type, ygo_api::card_info::Type::LinkMonster);
    assert_eq!(card.frame_type, "link");
    assert_eq!(
        card.ygoprodeck_url,
        "https://ygoprodeck.com/card/linkuriboh-8904"
    );

    assert!(card.card_images.len() > 0);

    assert!(card.misc_info.is_none());
}

#[tokio::test]
async fn it_get_by_konami_id() {
    let client = ygo_api::Client::builder()
        .build()
        .expect("Failed to create client");

    let request = ygo_api::card_info::Request::builder()
        .konami_id(12786)
        .build();

    let res = client.get(request).await.expect("Failed to perform get");

    assert_eq!(res.data.len(), 1);

    let card = &res.data[0];

    assert_eq!(card.id, 85115440);
    assert_eq!(card.name, "Zoodiac Broadbull");
    assert_eq!(card.card_type, ygo_api::card_info::Type::XYZMonster);
    assert_eq!(card.frame_type, "xyz");
    assert_eq!(
        card.ygoprodeck_url,
        "https://ygoprodeck.com/card/zoodiac-broadbull-8349"
    );
    assert_eq!(card.race, Some(ygo_api::card_info::Race::BeastWarrior));
    assert_eq!(card.atk, Some(-1));
    assert_eq!(card.def, Some(-1));
    assert_eq!(card.level, Some(4));
    assert_eq!(card.attribute, Some(ygo_api::card_info::Attribute::EARTH));

    assert!(card.card_images.len() > 0);

    assert!(card.misc_info.is_none());
}

#[tokio::test]
async fn it_get_misc_yes_shows_additional_info() {
    let client = ygo_api::Client::builder()
        .build()
        .expect("Failed to create client");

    let request = ygo_api::card_info::Request::builder()
        .id(30241314)
        .misc(true)
        .build();

    let res = client.get(request).await.expect("Failed to perform get");

    assert_eq!(res.data.len(), 1);

    let card = &res.data[0];

    assert_eq!(card.id, 30241314);
    assert_eq!(card.name, "Macro Cosmos");
    assert_eq!(card.card_type, ygo_api::card_info::Type::TrapCard);
    assert_eq!(card.frame_type, "trap");
    assert_eq!(card.race, Some(ygo_api::card_info::Race::Continuous));

    assert!(card.card_images.len() > 0);

    assert!(
        card.misc_info.as_ref().is_some_and(|v| {
            v.treated_as.is_none() && v.konami_id == Some(6682) && v.has_effect
        })
    );
}

#[tokio::test]
async fn it_get_card_image_success() {
    let client = ygo_api::Client::builder()
        .build()
        .expect("Failed to create client");

    let res = client
        .get_image(
            &ygo_api::card_info::CardImage {
                id: 44001993,
                url: String::from("https://images.ygoprodeck.com/images/cards/44001993.jpg"),
                url_small: String::from(
                    "https://images.ygoprodeck.com/images/cards_small/44001993.jpg",
                ),
                url_cropped: String::from(
                    "https://images.ygoprodeck.com/images/cards_cropped/44001993.jpg",
                ),
            },
            ygo_api::card_info::ImageType::Default,
        )
        .await
        .expect("Failed to get card image");
    assert!(res.len() > 0);
}

#[tokio::test]
async fn it_get_all_cards() {
    let client = ygo_api::Client::builder()
        .build()
        .expect("Failed to create client");

    let request = ygo_api::card_info::Request::builder()
        .build();

    let res = client.get(request).await.expect("Failed to perform get");

    assert!(res.data.len() > 10000);
}