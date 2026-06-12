wit_bindgen::generate!({
    path: "../../wit/v0.0.1",
    world: "extension",
});

use extension_api::{
    BarcodeInfo, BarcodeLookupRequest, CURRENT_EXTENSION_API_VERSION, ExtensionPoint,
    ExtensionRequest, ExtensionResponse,
};

struct BarcodeOpenFoodFacts;

impl Guest for BarcodeOpenFoodFacts {
    fn invoke(request: Vec<u8>) -> Result<Vec<u8>, String> {
        let request: ExtensionRequest = serde_json::from_slice(&request)
            .map_err(|error| format!("invalid request envelope: {error}"))?;

        if request.api_version != CURRENT_EXTENSION_API_VERSION {
            return Err(format!(
                "unsupported extension API version `{}`",
                request.api_version
            ));
        }

        if request.point != ExtensionPoint::BarcodeLookup {
            return Err(format!("unsupported extension point `{}`", request.point));
        }

        let payload: BarcodeLookupRequest = request
            .decode_payload()
            .map_err(|error| format!("invalid barcode lookup payload: {error}"))?;

        jixiangup::extension::host::log("info", &format!("looking up barcode {}", payload.barcode));
        jixiangup::extension::host::cache_set("last-barcode", &payload.barcode);

        let product_name = jixiangup::extension::host::get_config("fixture.product_name")
            .unwrap_or_else(|| "OpenFoodFacts fixture product".to_string());
        let brand = jixiangup::extension::host::get_config("fixture.brand")
            .unwrap_or_else(|| "Fixture Brand".to_string());

        let info = BarcodeInfo {
            barcode: payload.barcode,
            product_name,
            brand,
            source: "barcode.openfoodfacts".to_string(),
        };
        let response = ExtensionResponse::new(
            CURRENT_EXTENSION_API_VERSION,
            ExtensionPoint::BarcodeLookup,
            &info,
        )
        .map_err(|error| format!("failed to encode response: {error}"))?;

        serde_json::to_vec(&response)
            .map_err(|error| format!("failed to serialize response: {error}"))
    }
}

export!(BarcodeOpenFoodFacts);
