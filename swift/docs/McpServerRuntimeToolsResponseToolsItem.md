# McpServerRuntimeToolsResponseToolsItem

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** |  | [optional] 
**hash** | **String** |  | [optional] 
**approvedHash** | **String** |  | [optional] 
**approved** | **Bool** |  | [optional] 
**grantable** | **Bool** | Only present, as false, for a tool whose name is longer than 80 bytes of UTF-8 or holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;. LumoAuth records such a tool and never approves or grants it. | [optional] 
**notGrantableReason** | **String** |  | [optional] 
**message** | **String** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


