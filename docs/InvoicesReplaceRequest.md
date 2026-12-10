# InvoicesReplaceRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**client_name** | **String** |  | 
**client_email** | **String** |  | 
**client_address** | Option<**String**> |  | [optional]
**line_items** | [**Vec<models::InvoicesReplaceRequestLineItemsInner>**](invoices_replace_request_lineItems_inner.md) |  | 
**currency** | Option<**String**> |  | [optional]
**tax_basis_points** | Option<**i32**> | 20% is 2000. | [optional]
**notes** | Option<**String**> |  | [optional]
**due_at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


