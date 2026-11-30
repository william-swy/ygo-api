# Description
Wrapper around the YGOProDeck API. 

See https://ygoprodeck.com/api-guide/ for reference

Currently a minimal wrapper. Future plans to use stricter types

# Example

```
let client = ygo_api::Client::builder().build().expect("Failed to create client");

let request = ygo_api::card_info::Request::builder()
    .name("Dark Magician")
    .build();

let res = client.get(request).await.expect("Failed to perform get");

assert_eq!(res.data.len(), 1);

let card = &res.data[0];

assert_eq!(card.id, 46986414);
assert_eq!(card.name, "Dark Magician");
assert_eq!(card.card_type, "Normal Monster");
assert_eq!(card.frame_type, "normal");
assert_eq!(card.desc, "''The ultimate wizard in terms of attack and defense.''");
assert_eq!(card.ygoprodeck_url, "https://ygoprodeck.com/card/dark-magician-4003");

assert!(card.card_images.len() > 0);

assert!(card.misc_info.is_none());
```