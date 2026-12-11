# ThemesImportRequestDocument

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**format** | Option<[**serde_json::Value**](.md)> |  | 
**version** | Option<[**serde_json::Value**](.md)> |  | 
**name** | Option<**String**> |  | [optional]
**exported_at** | Option<**String**> |  | [optional]
**theme** | [**models::PagesThemeRequestTheme**](pages_theme_request_theme.md) |  | 
**blocks** | Option<[**Vec<models::ThemesImportRequestDocumentBlocksInner>**](themes_import_request_document_blocks_inner.md)> |  | [optional]
**translations** | Option<[**Vec<models::DraftsSaveRequestTranslationsInner>**](drafts_save_request_translations_inner.md)> | Name, bio and SEO per language; block text travels on each block’s locales. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


