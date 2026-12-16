# AdminTetherPolicyUpdateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | Option<**i32**> | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional]
**categories** | Option<**std::collections::HashMap<String, String>**> | Category => level. Categories: sessions, prompts, shell, shell_output, file_reads, file_edits, mcp, web, skills, subagents, model, other. | [optional]
**limits** | Option<[**models::AdminTetherPolicyUpdateRequestLimits**](AdminTetherPolicyUpdateRequestLimits.md)> |  | [optional]
**redaction** | Option<[**models::AdminTetherPolicyUpdateRequestRedaction**](AdminTetherPolicyUpdateRequestRedaction.md)> |  | [optional]
**paths** | Option<[**models::AdminTetherPolicyUpdateRequestPaths**](AdminTetherPolicyUpdateRequestPaths.md)> |  | [optional]
**tools** | Option<**std::collections::HashMap<String, bool>**> | Coding tool => recorded or not. | [optional]
**notice** | Option<[**models::AdminTetherPolicyUpdateRequestNotice**](AdminTetherPolicyUpdateRequestNotice.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


