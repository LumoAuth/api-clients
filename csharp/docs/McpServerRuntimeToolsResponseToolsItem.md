# LumoAuth.ApiClient.Model.McpServerRuntimeToolsResponseToolsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | **string** |  | [optional] 
**Hash** | **string** |  | [optional] 
**ApprovedHash** | **string** |  | [optional] 
**Approved** | **bool** |  | [optional] 
**Grantable** | **bool** | Only present, as false, for a tool whose name is longer than 80 bytes of UTF-8 or holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;. LumoAuth records such a tool and never approves or grants it. | [optional] 
**NotGrantableReason** | **string** |  | [optional] 
**Message** | **string** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

