# Description
Wrapper around the YGOProDeck API. 

See https://ygoprodeck.com/api-guide/ for reference.

Currently a minimal wrapper. Future plans to use stricter types.

# Usage
Add the following to `Cargo.toml`
```
ygo_api = {git = "https://github.com/william-swy/ygo-api.git"}
```
Can pin to specific revision if required.

# Example

Getting card info
```rust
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

Getting card images
```rust
let client = ygo_api::Client::builder().build().expect("Failed to create client");

let request = ygo_api::card_info::Request::builder()
    .name("Dark Magician")
    .build();

let res = client.get(request).await.expect("Failed to perform get");

let card = &res.data[0];

for image in card.card_images {
    let data = client.get_image(image).await.expect("Failed to get image");

    std::fs::write(format!("dark_magician_{}.jpg", image.id), data);
}

```