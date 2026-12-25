# # McpServerRuntimeToolsResponseToolsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **string** |  | [optional]
**hash** | **string** |  | [optional]
**approvedHash** | **string** |  | [optional]
**approved** | **bool** |  | [optional]
**grantable** | **bool** | Only present, as false, for a tool whose name is longer than 80 bytes of UTF-8 or holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;. LumoAuth records such a tool and never approves or grants it. | [optional]
**notGrantableReason** | **string** |  | [optional]
**message** | **string** |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
