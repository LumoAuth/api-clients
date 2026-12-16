# # AdminTetherRulesReplaceRequestListItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **string** |  | [optional]
**name** | **string** |  |
**effect** | **string** |  |
**enabled** | **bool** |  | [optional] [default to true]
**match** | **array<string,string[]>** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. |
**message** | **string** |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
