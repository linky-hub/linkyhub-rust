# PagesThemeRequestThemeResponsiveMobileComponentsPageSettingsSeo

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**index** | Option<**bool**> | Let search engines list the page. Default true (drafts and locked pages are never indexed). | [optional]
**follow** | Option<**bool**> | Let search engines follow the page’s links. Default true. | [optional]
**noarchive** | Option<**bool**> | Ask search engines not to keep a cached copy. Default false. | [optional]
**noimageindex** | Option<**bool**> | Ask search engines not to index the page’s images. Default false. | [optional]
**og_type** | Option<**String**> | Open Graph type. Default profile. | [optional]
**twitter_card** | Option<**String**> | X/Twitter card size. Default summary_large_image. | [optional]
**twitter_handle** | Option<**String**> | The creator’s X handle (twitter:creator). | [optional]
**og_image_alt** | Option<**String**> | Alt text of the share image. Default the page title. | [optional]
**site_name** | Option<**String**> | og:site_name, {name}/{username} filled in. Default {name}. | [optional]
**twitter_site** | Option<**String**> | twitter:site handle. Default none. | [optional]
**locked_preview** | Option<**String**> | Password-protected pages: full shares name and bio as usual; minimal shares only the name. Default full. | [optional]
**share_image_host** | Option<**String**> | Served through your own site (proxy): site links the share image on your address (needs a proxy snippet copied after this option existed). Default linkyhub. | [optional]
**schema_type** | Option<**String**> | What the page is about. Default Person. | [optional]
**schema_same_as** | Option<**String**> | auto: the social links become sameAs. Default auto. | [optional]
**schema_blocks** | Option<**bool**> | Include the blocks’ nodes (FAQ, products, events, reviews, videos, locations, releases). Default true. | [optional]
**include_in_sitemap** | Option<**bool**> | List the page in sitemaps. Default true (never when not indexed). | [optional]
**verify_google** | Option<**String**> | google-site-verification content. | [optional]
**verify_bing** | Option<**String**> | msvalidate.01 content. | [optional]
**verify_pinterest** | Option<**String**> | p:domain_verify content. | [optional]
**verify_yandex** | Option<**String**> | yandex-verification content. | [optional]
**verify_facebook** | Option<**String**> | facebook-domain-verification content. | [optional]
**title_suffix** | Option<**String**> | Appended to the title, e.g. \" | Shop\". Default none. | [optional]
**description_max_length** | Option<**i32**> | Trim the description at a word boundary to this length. Unset = as written. | [optional]
**og_locale** | Option<**bool**> | Emit og:locale and og:locale:alternate from the page’s languages. Default true. | [optional]
**canonical** | Option<**String**> | auto: site URL > custom domain > Linky Hub URL; verified: like auto, but the site URL only once the site check has passed; url: canonicalUrl. Default auto. | [optional]
**canonical_url** | Option<**String**> | The canonical when canonical is url. | [optional]
**site_recheck_days** | Option<**i32**> | canonical verified: re-run the site check this often (days); a site that no longer serves the page loses the mark. 0 = never. Default 7. | [optional]
**ai_crawlers** | Option<**String**> | On a custom domain, robots.txt allows or blocks AI crawlers (GPTBot, ClaudeBot, PerplexityBot…). Default allow. | [optional]
**llms_txt** | Option<**bool**> | Serve an llms.txt for the page (/{username}/llms.txt, /llms.txt on a custom domain). Default false. | [optional]
**index_now** | Option<**bool**> | Tell IndexNow engines (Bing, Yandex…) when the page changes. Default false. | [optional]
**rename_redirect_days** | Option<**i32**> | After a username change, the old /{username} redirects here for this many days. Default 0 (off). | [optional]
**preload_hero** | Option<**bool**> | Load the header avatar first (fetchpriority=high) for a faster LCP. Default false. | [optional]
**list_in_sitemap** | Option<**bool**> | List the page in the linkyhub.net sitemap. Default false. | [optional]
**sitemap_priority** | Option<**f64**> | Sitemap priority, 0–1. Default 0.5 (not emitted when unset). | [optional]
**focus_keyword** | Option<**String**> | Keyword the SEO checklist looks for in title, description, name and alt text. | [optional]
**checklist** | Option<**bool**> | Show the SEO checklist in the editor. Default true. | [optional]
**publish_warnings** | Option<**bool**> | Show the count of open SEO checklist items on the Publish button. Default true. | [optional]
**preview_targets** | Option<**String**> | Previews in the SEO tab: all (Google, iMessage, X), google, share (iMessage and X) or none. Default all. | [optional]
**structured_data** | Option<**bool**> | One schema.org JSON-LD graph: ProfilePage and its entity, plus FAQ, products, events, reviews, videos, releases and locations from blocks (schemaBlocks; each block can opt out). Default false. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


