# PagesThemeRequestThemeResponsiveMobileComponentsPageSettingsCache

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cdn** | Option<**bool**> | Let CDNs (yours or ours) cache this page when nothing on it varies per visitor. Default false. | [optional]
**s_max_age** | Option<**i32**> | Seconds a CDN may serve its copy. Default 300. | [optional]
**stale_while_revalidate** | Option<**i32**> | Seconds a CDN may serve a stale copy while it refetches. Default 3600. | [optional]
**cloudflare_purge** | Option<**bool**> | Purge your own Cloudflare zone (Integrations → Cloudflare) when the page changes. Default false. | [optional]
**cloudflare_purge_mode** | Option<**String**> | files: every URL of the page (base, each language, ?lang=), any plan. prefixes: also purge by path prefix (Cloudflare Enterprise). Default files. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


