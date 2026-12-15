# AdminTetherRulesReplaceRequestListItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | Pointer to **string** |  | [optional] 
**Name** | **string** |  | 
**Effect** | **string** |  | 
**Enabled** | Pointer to **bool** |  | [optional] [default to true]
**Match** | **map[string][]string** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. | 
**Message** | Pointer to **NullableString** |  | [optional] 

## Methods

### NewAdminTetherRulesReplaceRequestListItem

`func NewAdminTetherRulesReplaceRequestListItem(name string, effect string, match map[string][]string, ) *AdminTetherRulesReplaceRequestListItem`

NewAdminTetherRulesReplaceRequestListItem instantiates a new AdminTetherRulesReplaceRequestListItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminTetherRulesReplaceRequestListItemWithDefaults

`func NewAdminTetherRulesReplaceRequestListItemWithDefaults() *AdminTetherRulesReplaceRequestListItem`

NewAdminTetherRulesReplaceRequestListItemWithDefaults instantiates a new AdminTetherRulesReplaceRequestListItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetId

`func (o *AdminTetherRulesReplaceRequestListItem) GetId() string`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetIdOk() (*string, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *AdminTetherRulesReplaceRequestListItem) SetId(v string)`

SetId sets Id field to given value.

### HasId

`func (o *AdminTetherRulesReplaceRequestListItem) HasId() bool`

HasId returns a boolean if a field has been set.

### GetName

`func (o *AdminTetherRulesReplaceRequestListItem) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AdminTetherRulesReplaceRequestListItem) SetName(v string)`

SetName sets Name field to given value.


### GetEffect

`func (o *AdminTetherRulesReplaceRequestListItem) GetEffect() string`

GetEffect returns the Effect field if non-nil, zero value otherwise.

### GetEffectOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetEffectOk() (*string, bool)`

GetEffectOk returns a tuple with the Effect field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEffect

`func (o *AdminTetherRulesReplaceRequestListItem) SetEffect(v string)`

SetEffect sets Effect field to given value.


### GetEnabled

`func (o *AdminTetherRulesReplaceRequestListItem) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *AdminTetherRulesReplaceRequestListItem) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.

### HasEnabled

`func (o *AdminTetherRulesReplaceRequestListItem) HasEnabled() bool`

HasEnabled returns a boolean if a field has been set.

### GetMatch

`func (o *AdminTetherRulesReplaceRequestListItem) GetMatch() map[string][]string`

GetMatch returns the Match field if non-nil, zero value otherwise.

### GetMatchOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetMatchOk() (*map[string][]string, bool)`

GetMatchOk returns a tuple with the Match field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMatch

`func (o *AdminTetherRulesReplaceRequestListItem) SetMatch(v map[string][]string)`

SetMatch sets Match field to given value.


### GetMessage

`func (o *AdminTetherRulesReplaceRequestListItem) GetMessage() string`

GetMessage returns the Message field if non-nil, zero value otherwise.

### GetMessageOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetMessageOk() (*string, bool)`

GetMessageOk returns a tuple with the Message field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMessage

`func (o *AdminTetherRulesReplaceRequestListItem) SetMessage(v string)`

SetMessage sets Message field to given value.

### HasMessage

`func (o *AdminTetherRulesReplaceRequestListItem) HasMessage() bool`

HasMessage returns a boolean if a field has been set.

### SetMessageNil

`func (o *AdminTetherRulesReplaceRequestListItem) SetMessageNil(b bool)`

 SetMessageNil sets the value for Message to be an explicit nil

### UnsetMessage
`func (o *AdminTetherRulesReplaceRequestListItem) UnsetMessage()`

UnsetMessage ensures that no value is present for Message, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


