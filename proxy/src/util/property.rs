use anyhow::Result;
use protocol::types::Property;

pub fn get_texture_property(response: reqwest::blocking::Response) -> Result<Property> {
    let bytes = response.bytes()?;
    let raw_json = str::from_utf8(&bytes)?;
    let json = json::parse(raw_json)?;

    let textures_property = Property {
        name: json["properties"][0]["name"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        value: json["properties"][0]["value"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        signature: Some(
            json["properties"][0]["signature"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        ),
    };

    Ok(textures_property)
}
