# McpServerRuntimeToolsResponseToolsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional]
**hash** | Option<**String**> |  | [optional]
**approved_hash** | Option<**String**> |  | [optional]
**approved** | Option<**bool**> |  | [optional]
**grantable** | Option<**bool**> | Only present, as false, for a tool whose name is longer than 80 bytes of UTF-8 or holds \"/\", \":\", \"#\" or \"*\". LumoAuth records such a tool and never approves or grants it. | [optional]
**not_grantable_reason** | Option<**String**> |  | [optional]
**message** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


