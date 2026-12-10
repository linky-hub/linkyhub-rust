# AppsCreateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**slug** | **String** | Lowercase letters, numbers and single hyphens. Fixed once registered. | 
**name** | **String** |  | 
**tagline** | Option<**String**> |  | [optional]
**description** | Option<**String**> |  | [optional]
**homepage_url** | **String** | https, on a public host. | 
**widget_url** | Option<**String**> | Framed on pages that connect the app. Omit for an API-only app. | [optional]
**redirect_uris** | **Vec<String>** | Matched exactly. Public clients may also use http://127.0.0.1:<port> or com.example.app:/callback. | 
**category** | Option<**String**> |  | [optional]
**scopes** | **Vec<String>** | Catalogue scopes the app will ask creators for. | 
**is_public** | Option<**bool**> | No secret: mobile, desktop and CLI apps (PKCE and the device flow). Fixed once registered. | [optional]
**accept_terms** | Option<[**serde_json::Value**](.md)> |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


