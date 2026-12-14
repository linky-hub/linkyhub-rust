# PagesThemeRequestThemeResponsiveMobileComponentsPageSettingsConsent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**mode** | Option<**String**> | banner: tracking pixels load only after the visitor accepts. Default none (pixels load at once). | [optional]
**regions** | Option<**String**> | Who sees the banner: everyone, or only visitors in the EU/EEA, UK and Switzerland (unknown country counts as EU). Default eu-uk. | [optional]
**remember_days** | Option<**i32**> | Days a choice is remembered. Default 180. | [optional]
**position** | Option<**String**> | Where the banner sits. Default bottom. | [optional]
**style** | Option<**String**> | Full-width bar or a floating card. Default bar. | [optional]
**show_reject** | Option<**bool**> | Show a Reject button next to Accept. Default true. | [optional]
**google_consent_mode** | Option<**bool**> | Load Google Analytics at once in Consent Mode (no cookies until accepted). Default true. | [optional]
**granular** | Option<**bool**> | Banner gets a Preferences panel with an Analytics and a Marketing switch. Default false (Accept/Reject only). | [optional]
**provider** | Option<**String**> | Who asks for consent: builtin (our banner) or the creator’s own consent tool, connected under Pixels. A tool replaces the banner and gates pixels by its own per-category answer; nothing loads until it grants. Default builtin. | [optional]
**respect_gpc** | Option<**bool**> | Treat Global Privacy Control / Do Not Track as a reject. Default false. | [optional]
**gpc_scope** | Option<**String**> | What GPC/DNT rejects: marketing only, or analytics too. Default marketing. | [optional]
**eu_mode** | Option<**String**> | EU/EEA, UK, Switzerland (and unknown country). Default opt-in. | [optional]
**us_mode** | Option<**String**> | US states with privacy laws (all of the US when the state is unknown). Default: as otherMode. | [optional]
**other_mode** | Option<**String**> | Everywhere else. Default opt-in with regions all, else none. | [optional]
**reopen_link** | Option<**String**> | Where the “Cookie settings” link sits once a choice is made (label: consentSettings). Default none; window.lhConsent.open() works either way. | [optional]
**do_not_sell_link** | Option<**bool**> | In opt-out regions, show “Do not sell or share my personal information” in the footer (label: doNotSell). Default true. | [optional]
**client_geo** | Option<**bool**> | When the server cannot place the visitor (a creator proxy that forwards no visitor IP), the browser asks Linky Hub for its own country/state (up to 1.5 s) before falling back to the strictest rules. Default true. | [optional]
**cmp_timeout_ms** | Option<**i32**> | With a consent tool: how long to wait for its answer before falling back to our own rule, and only in a detected opt-out region (unknown region stays closed). Default 3000. | [optional]
**lucida_mode** | Option<**String**> | Lucida before analytics consent. block: not loaded until granted; cookieless: loads at once, counting anonymously with no lc_* cookies or replay (needs cookieless mode on in the Lucida project), upgraded to full identity when analytics is granted. Default block. | [optional]
**reload_on_withdraw** | Option<**bool**> | Reload the page after a visitor withdraws consent, as well as revoking at once. Default false. | [optional]
**records** | Option<**bool**> | Keep proof of each choice (pseudonymous id, choices, banner version, region, browser family; no IP). Default false. | [optional]
**record_retention_months** | Option<**i32**> | Months consent records are kept. Default 12. | [optional]
**google_mode** | Option<**String**> | Consent Mode v2. basic: only Google Analytics loads before consent (as before); advanced: Google Ads and GTM load too, sending cookieless pings until granted. Default basic. | [optional]
**google_url_passthrough** | Option<**bool**> | Consent Mode url_passthrough: carry ad click ids in links while cookies are denied. Default false. | [optional]
**google_ads_data_redaction** | Option<**bool**> | Consent Mode ads_data_redaction while ad_storage is denied. Default false. | [optional]
**google_wait_for_update** | Option<**i32**> | Consent Mode wait_for_update in ms (0 = off). Default 0. | [optional]
**google_region_defaults** | Option<**bool**> | Apply the denied defaults only to EU/EEA, UK and Switzerland; granted elsewhere. Default false (denied everywhere). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


