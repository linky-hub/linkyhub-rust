# AppsUpdateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional]
**tagline** | Option<**String**> |  | [optional]
**description** | Option<**String**> |  | [optional]
**homepage_url** | Option<**String**> | https, on a public host. | [optional]
**widget_url** | Option<**String**> | Framed on pages that connect the app. Omit for an API-only app. | [optional]
**redirect_uris** | Option<**Vec<String>**> | Matched exactly. Public clients may also use http://127.0.0.1:<port> or com.example.app:/callback. | [optional]
**category** | Option<**String**> |  | [optional]
**scopes** | Option<**Vec<String>**> | Catalogue scopes the app will ask creators for. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


