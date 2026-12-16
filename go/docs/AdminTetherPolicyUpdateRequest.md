# AdminTetherPolicyUpdateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Version** | Pointer to **int32** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] 
**Categories** | Pointer to **map[string]string** | Category &#x3D;&gt; level. Categories: sessions, prompts, shell, shell_output, file_reads, file_edits, mcp, web, skills, subagents, model, other. | [optional] 
**Limits** | Pointer to [**AdminTetherPolicyUpdateRequestLimits**](AdminTetherPolicyUpdateRequestLimits.md) |  | [optional] 
**Redaction** | Pointer to [**AdminTetherPolicyUpdateRequestRedaction**](AdminTetherPolicyUpdateRequestRedaction.md) |  | [optional] 
**Paths** | Pointer to [**AdminTetherPolicyUpdateRequestPaths**](AdminTetherPolicyUpdateRequestPaths.md) |  | [optional] 
**Tools** | Pointer to **map[string]bool** | Coding tool &#x3D;&gt; recorded or not. | [optional] 
**Notice** | Pointer to [**AdminTetherPolicyUpdateRequestNotice**](AdminTetherPolicyUpdateRequestNotice.md) |  | [optional] 

## Methods

### NewAdminTetherPolicyUpdateRequest

`func NewAdminTetherPolicyUpdateRequest() *AdminTetherPolicyUpdateRequest`

NewAdminTetherPolicyUpdateRequest instantiates a new AdminTetherPolicyUpdateRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminTetherPolicyUpdateRequestWithDefaults

`func NewAdminTetherPolicyUpdateRequestWithDefaults() *AdminTetherPolicyUpdateRequest`

NewAdminTetherPolicyUpdateRequestWithDefaults instantiates a new AdminTetherPolicyUpdateRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetVersion

`func (o *AdminTetherPolicyUpdateRequest) GetVersion() int32`

GetVersion returns the Version field if non-nil, zero value otherwise.

### GetVersionOk

`func (o *AdminTetherPolicyUpdateRequest) GetVersionOk() (*int32, bool)`

GetVersionOk returns a tuple with the Version field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVersion

`func (o *AdminTetherPolicyUpdateRequest) SetVersion(v int32)`

SetVersion sets Version field to given value.

### HasVersion

`func (o *AdminTetherPolicyUpdateRequest) HasVersion() bool`

HasVersion returns a boolean if a field has been set.

### GetCategories

`func (o *AdminTetherPolicyUpdateRequest) GetCategories() map[string]string`

GetCategories returns the Categories field if non-nil, zero value otherwise.

### GetCategoriesOk

`func (o *AdminTetherPolicyUpdateRequest) GetCategoriesOk() (*map[string]string, bool)`

GetCategoriesOk returns a tuple with the Categories field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCategories

`func (o *AdminTetherPolicyUpdateRequest) SetCategories(v map[string]string)`

SetCategories sets Categories field to given value.

### HasCategories

`func (o *AdminTetherPolicyUpdateRequest) HasCategories() bool`

HasCategories returns a boolean if a field has been set.

### GetLimits

`func (o *AdminTetherPolicyUpdateRequest) GetLimits() AdminTetherPolicyUpdateRequestLimits`

GetLimits returns the Limits field if non-nil, zero value otherwise.

### GetLimitsOk

`func (o *AdminTetherPolicyUpdateRequest) GetLimitsOk() (*AdminTetherPolicyUpdateRequestLimits, bool)`

GetLimitsOk returns a tuple with the Limits field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLimits

`func (o *AdminTetherPolicyUpdateRequest) SetLimits(v AdminTetherPolicyUpdateRequestLimits)`

SetLimits sets Limits field to given value.

### HasLimits

`func (o *AdminTetherPolicyUpdateRequest) HasLimits() bool`

HasLimits returns a boolean if a field has been set.

### GetRedaction

`func (o *AdminTetherPolicyUpdateRequest) GetRedaction() AdminTetherPolicyUpdateRequestRedaction`

GetRedaction returns the Redaction field if non-nil, zero value otherwise.

### GetRedactionOk

`func (o *AdminTetherPolicyUpdateRequest) GetRedactionOk() (*AdminTetherPolicyUpdateRequestRedaction, bool)`

GetRedactionOk returns a tuple with the Redaction field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRedaction

`func (o *AdminTetherPolicyUpdateRequest) SetRedaction(v AdminTetherPolicyUpdateRequestRedaction)`

SetRedaction sets Redaction field to given value.

### HasRedaction

`func (o *AdminTetherPolicyUpdateRequest) HasRedaction() bool`

HasRedaction returns a boolean if a field has been set.

### GetPaths

`func (o *AdminTetherPolicyUpdateRequest) GetPaths() AdminTetherPolicyUpdateRequestPaths`

GetPaths returns the Paths field if non-nil, zero value otherwise.

### GetPathsOk

`func (o *AdminTetherPolicyUpdateRequest) GetPathsOk() (*AdminTetherPolicyUpdateRequestPaths, bool)`

GetPathsOk returns a tuple with the Paths field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPaths

`func (o *AdminTetherPolicyUpdateRequest) SetPaths(v AdminTetherPolicyUpdateRequestPaths)`

SetPaths sets Paths field to given value.

### HasPaths

`func (o *AdminTetherPolicyUpdateRequest) HasPaths() bool`

HasPaths returns a boolean if a field has been set.

### GetTools

`func (o *AdminTetherPolicyUpdateRequest) GetTools() map[string]bool`

GetTools returns the Tools field if non-nil, zero value otherwise.

### GetToolsOk

`func (o *AdminTetherPolicyUpdateRequest) GetToolsOk() (*map[string]bool, bool)`

GetToolsOk returns a tuple with the Tools field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTools

`func (o *AdminTetherPolicyUpdateRequest) SetTools(v map[string]bool)`

SetTools sets Tools field to given value.

### HasTools

`func (o *AdminTetherPolicyUpdateRequest) HasTools() bool`

HasTools returns a boolean if a field has been set.

### GetNotice

`func (o *AdminTetherPolicyUpdateRequest) GetNotice() AdminTetherPolicyUpdateRequestNotice`

GetNotice returns the Notice field if non-nil, zero value otherwise.

### GetNoticeOk

`func (o *AdminTetherPolicyUpdateRequest) GetNoticeOk() (*AdminTetherPolicyUpdateRequestNotice, bool)`

GetNoticeOk returns a tuple with the Notice field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetNotice

`func (o *AdminTetherPolicyUpdateRequest) SetNotice(v AdminTetherPolicyUpdateRequestNotice)`

SetNotice sets Notice field to given value.

### HasNotice

`func (o *AdminTetherPolicyUpdateRequest) HasNotice() bool`

HasNotice returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


