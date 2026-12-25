# LumoAuth.ApiClient.Model.McpServerRuntimeEventsRequestEventsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Type** | **string** |  | 
**Reason** | **string** | &#x60;request_refused&#x60; only. | [optional] 
**Tool** | **string** |  | [optional] 
**Count** | **int** | &#x60;request_refused&#x60; only. | [optional] 
**ActionId** | **string** | &#x60;tool_outcome&#x60; only: the &#x60;Lumo-Action-Id&#x60; of the decision that allowed the call. | [optional] 
**Outcome** | **string** | &#x60;tool_outcome&#x60; only. | [optional] 
**DurationMs** | **int** | &#x60;tool_outcome&#x60; only: how long the tool ran. | [optional] 
**ErrorCode** | **string** | &#x60;tool_outcome&#x60; only: a short code (1 to 64 letters, digits, \&quot;_\&quot;, \&quot;.\&quot;, \&quot;:\&quot; or \&quot;-\&quot;), never a message. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

