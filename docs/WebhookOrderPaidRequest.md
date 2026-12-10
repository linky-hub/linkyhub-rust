# WebhookOrderPaidRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Also the webhook-id header; the same on every retry. | 
**r#type** | Option<[**serde_json::Value**](.md)> |  | 
**timestamp** | Option<**f64**> |  | [optional]
**creator** | Option<[**models::WebhookOrderPaidRequestCreator**](webhook_order_paid_request_creator.md)> |  | [optional]
**data** | [**serde_json::Value**](.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


