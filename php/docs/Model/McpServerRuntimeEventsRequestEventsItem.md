# # McpServerRuntimeEventsRequestEventsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **string** |  |
**reason** | **string** | &#x60;request_refused&#x60; only. | [optional]
**tool** | **string** |  | [optional]
**count** | **int** | &#x60;request_refused&#x60; only. | [optional]
**actionId** | **string** | &#x60;tool_outcome&#x60; only: the &#x60;Lumo-Action-Id&#x60; of the decision that allowed the call. | [optional]
**outcome** | **string** | &#x60;tool_outcome&#x60; only. | [optional]
**durationMs** | **int** | &#x60;tool_outcome&#x60; only: how long the tool ran. | [optional]
**errorCode** | **string** | &#x60;tool_outcome&#x60; only: a short code (1 to 64 letters, digits, \&quot;_\&quot;, \&quot;.\&quot;, \&quot;:\&quot; or \&quot;-\&quot;), never a message. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
