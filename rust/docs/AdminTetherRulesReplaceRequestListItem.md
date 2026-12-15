# AdminTetherRulesReplaceRequestListItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**name** | **String** |  | 
**effect** | **String** |  | 
**enabled** | Option<**bool**> |  | [optional][default to true]
**r#match** | [**std::collections::HashMap<String, Vec<String>>**](Vec.md) | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. | 
**message** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


