# LumoAuth.ApiClient.Model.CreateApprovalResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ApprovalToken** | **string** |  | [optional] 
**Status** | **string** |  | [optional] 
**ExpiresAt** | **DateTime** |  | [optional] 
**TaskId** | **string** |  | [optional] 
**Impact** | **string** |  | [optional] 
**Delivery** | **List&lt;CreateApprovalResponse.DeliveryEnum&gt;** | Where the request went: &#x60;push&#x60; (the LumoAuth app), &#x60;slack&#x60;, &#x60;discord&#x60;, &#x60;inbox&#x60; (the owner&#39;s approvals inbox in the portal; only for a request without on_behalf_of). | [optional] 
**ApprovalUrl** | **string** | Only for a request without on_behalf_of: the page where the owner answers after signing in. The address carries no credential; show it to the person who runs the agent. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

