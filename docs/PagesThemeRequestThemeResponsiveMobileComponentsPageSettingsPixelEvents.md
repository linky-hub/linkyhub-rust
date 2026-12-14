# PagesThemeRequestThemeResponsiveMobileComponentsPageSettingsPixelEvents

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**page_view** | Option<**bool**> | Send the page-view event. Default true. | [optional]
**link_click** | Option<**bool**> | Send a conversion event when a visitor opens a link. Default false. | [optional]
**link_click_event** | Option<**String**> | Which standard event a link click sends (mapped to each provider’s name). Default ViewContent. | [optional]
**email_signup** | Option<**bool**> | Send a Lead event when a visitor signs up to the newsletter. Default false. | [optional]
**checkout** | Option<**bool**> | Send an InitiateCheckout event when a visitor starts a checkout. Default false. | [optional]
**purchase** | Option<**bool**> | Send a Purchase event (value and currency) from the order page once a payment completes. Default false. | [optional]
**server_side** | Option<**bool**> | Also send Lead and Purchase from the server (Meta CAPI, TikTok Events API, GA4 Measurement Protocol, Pinterest, Snap, Reddit) for pixels with a server token, only with marketing consent; deduplicated by event id. Default false. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


