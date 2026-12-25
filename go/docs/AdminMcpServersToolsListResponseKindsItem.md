# AdminMcpServersToolsListResponseKindsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Kind** | Pointer to **string** |  | [optional] 
**Label** | Pointer to **string** |  | [optional] 
**Meaning** | Pointer to **string** |  | [optional] 
**Effects** | Pointer to **[]string** | The rule values that the kind may have. | [optional] 
**FollowsWrite** | Pointer to **bool** | True for execute, external and admin: the kind uses the rule for write while it has no rule of its own. | [optional] 
**Rule** | Pointer to **string** | The rule of the kind on this server now. | [optional] 

## Methods

### NewAdminMcpServersToolsListResponseKindsItem

`func NewAdminMcpServersToolsListResponseKindsItem() *AdminMcpServersToolsListResponseKindsItem`

NewAdminMcpServersToolsListResponseKindsItem instantiates a new AdminMcpServersToolsListResponseKindsItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpServersToolsListResponseKindsItemWithDefaults

`func NewAdminMcpServersToolsListResponseKindsItemWithDefaults() *AdminMcpServersToolsListResponseKindsItem`

NewAdminMcpServersToolsListResponseKindsItemWithDefaults instantiates a new AdminMcpServersToolsListResponseKindsItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetKind

`func (o *AdminMcpServersToolsListResponseKindsItem) GetKind() string`

GetKind returns the Kind field if non-nil, zero value otherwise.

### GetKindOk

`func (o *AdminMcpServersToolsListResponseKindsItem) GetKindOk() (*string, bool)`

GetKindOk returns a tuple with the Kind field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKind

`func (o *AdminMcpServersToolsListResponseKindsItem) SetKind(v string)`

SetKind sets Kind field to given value.

### HasKind

`func (o *AdminMcpServersToolsListResponseKindsItem) HasKind() bool`

HasKind returns a boolean if a field has been set.

### GetLabel

`func (o *AdminMcpServersToolsListResponseKindsItem) GetLabel() string`

GetLabel returns the Label field if non-nil, zero value otherwise.

### GetLabelOk

`func (o *AdminMcpServersToolsListResponseKindsItem) GetLabelOk() (*string, bool)`

GetLabelOk returns a tuple with the Label field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLabel

`func (o *AdminMcpServersToolsListResponseKindsItem) SetLabel(v string)`

SetLabel sets Label field to given value.

### HasLabel

`func (o *AdminMcpServersToolsListResponseKindsItem) HasLabel() bool`

HasLabel returns a boolean if a field has been set.

### GetMeaning

`func (o *AdminMcpServersToolsListResponseKindsItem) GetMeaning() string`

GetMeaning returns the Meaning field if non-nil, zero value otherwise.

### GetMeaningOk

`func (o *AdminMcpServersToolsListResponseKindsItem) GetMeaningOk() (*string, bool)`

GetMeaningOk returns a tuple with the Meaning field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMeaning

`func (o *AdminMcpServersToolsListResponseKindsItem) SetMeaning(v string)`

SetMeaning sets Meaning field to given value.

### HasMeaning

`func (o *AdminMcpServersToolsListResponseKindsItem) HasMeaning() bool`

HasMeaning returns a boolean if a field has been set.

### GetEffects

`func (o *AdminMcpServersToolsListResponseKindsItem) GetEffects() []string`

GetEffects returns the Effects field if non-nil, zero value otherwise.

### GetEffectsOk

`func (o *AdminMcpServersToolsListResponseKindsItem) GetEffectsOk() (*[]string, bool)`

GetEffectsOk returns a tuple with the Effects field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEffects

`func (o *AdminMcpServersToolsListResponseKindsItem) SetEffects(v []string)`

SetEffects sets Effects field to given value.

### HasEffects

`func (o *AdminMcpServersToolsListResponseKindsItem) HasEffects() bool`

HasEffects returns a boolean if a field has been set.

### GetFollowsWrite

`func (o *AdminMcpServersToolsListResponseKindsItem) GetFollowsWrite() bool`

GetFollowsWrite returns the FollowsWrite field if non-nil, zero value otherwise.

### GetFollowsWriteOk

`func (o *AdminMcpServersToolsListResponseKindsItem) GetFollowsWriteOk() (*bool, bool)`

GetFollowsWriteOk returns a tuple with the FollowsWrite field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFollowsWrite

`func (o *AdminMcpServersToolsListResponseKindsItem) SetFollowsWrite(v bool)`

SetFollowsWrite sets FollowsWrite field to given value.

### HasFollowsWrite

`func (o *AdminMcpServersToolsListResponseKindsItem) HasFollowsWrite() bool`

HasFollowsWrite returns a boolean if a field has been set.

### GetRule

`func (o *AdminMcpServersToolsListResponseKindsItem) GetRule() string`

GetRule returns the Rule field if non-nil, zero value otherwise.

### GetRuleOk

`func (o *AdminMcpServersToolsListResponseKindsItem) GetRuleOk() (*string, bool)`

GetRuleOk returns a tuple with the Rule field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRule

`func (o *AdminMcpServersToolsListResponseKindsItem) SetRule(v string)`

SetRule sets Rule field to given value.

### HasRule

`func (o *AdminMcpServersToolsListResponseKindsItem) HasRule() bool`

HasRule returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


