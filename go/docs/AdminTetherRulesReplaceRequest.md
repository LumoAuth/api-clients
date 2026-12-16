# AdminTetherRulesReplaceRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Version** | Pointer to **int32** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] 
**Fail** | Pointer to **string** | What a device does when it cannot read its rules. Not sent: no change. | [optional] 
**Message** | Pointer to **string** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional] 
**List** | [**[]AdminTetherRulesReplaceRequestListItem**](AdminTetherRulesReplaceRequestListItem.md) |  | 

## Methods

### NewAdminTetherRulesReplaceRequest

`func NewAdminTetherRulesReplaceRequest(list []AdminTetherRulesReplaceRequestListItem, ) *AdminTetherRulesReplaceRequest`

NewAdminTetherRulesReplaceRequest instantiates a new AdminTetherRulesReplaceRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminTetherRulesReplaceRequestWithDefaults

`func NewAdminTetherRulesReplaceRequestWithDefaults() *AdminTetherRulesReplaceRequest`

NewAdminTetherRulesReplaceRequestWithDefaults instantiates a new AdminTetherRulesReplaceRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetVersion

`func (o *AdminTetherRulesReplaceRequest) GetVersion() int32`

GetVersion returns the Version field if non-nil, zero value otherwise.

### GetVersionOk

`func (o *AdminTetherRulesReplaceRequest) GetVersionOk() (*int32, bool)`

GetVersionOk returns a tuple with the Version field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVersion

`func (o *AdminTetherRulesReplaceRequest) SetVersion(v int32)`

SetVersion sets Version field to given value.

### HasVersion

`func (o *AdminTetherRulesReplaceRequest) HasVersion() bool`

HasVersion returns a boolean if a field has been set.

### GetFail

`func (o *AdminTetherRulesReplaceRequest) GetFail() string`

GetFail returns the Fail field if non-nil, zero value otherwise.

### GetFailOk

`func (o *AdminTetherRulesReplaceRequest) GetFailOk() (*string, bool)`

GetFailOk returns a tuple with the Fail field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFail

`func (o *AdminTetherRulesReplaceRequest) SetFail(v string)`

SetFail sets Fail field to given value.

### HasFail

`func (o *AdminTetherRulesReplaceRequest) HasFail() bool`

HasFail returns a boolean if a field has been set.

### GetMessage

`func (o *AdminTetherRulesReplaceRequest) GetMessage() string`

GetMessage returns the Message field if non-nil, zero value otherwise.

### GetMessageOk

`func (o *AdminTetherRulesReplaceRequest) GetMessageOk() (*string, bool)`

GetMessageOk returns a tuple with the Message field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMessage

`func (o *AdminTetherRulesReplaceRequest) SetMessage(v string)`

SetMessage sets Message field to given value.

### HasMessage

`func (o *AdminTetherRulesReplaceRequest) HasMessage() bool`

HasMessage returns a boolean if a field has been set.

### GetList

`func (o *AdminTetherRulesReplaceRequest) GetList() []AdminTetherRulesReplaceRequestListItem`

GetList returns the List field if non-nil, zero value otherwise.

### GetListOk

`func (o *AdminTetherRulesReplaceRequest) GetListOk() (*[]AdminTetherRulesReplaceRequestListItem, bool)`

GetListOk returns a tuple with the List field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetList

`func (o *AdminTetherRulesReplaceRequest) SetList(v []AdminTetherRulesReplaceRequestListItem)`

SetList sets List field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


