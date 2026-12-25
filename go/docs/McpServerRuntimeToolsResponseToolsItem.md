# McpServerRuntimeToolsResponseToolsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | Pointer to **string** |  | [optional] 
**Hash** | Pointer to **string** |  | [optional] 
**ApprovedHash** | Pointer to **NullableString** |  | [optional] 
**Approved** | Pointer to **bool** |  | [optional] 
**Grantable** | Pointer to **bool** | Only present, as false, for a tool whose name is longer than 80 bytes of UTF-8 or holds \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot; or \&quot;*\&quot;. LumoAuth records such a tool and never approves or grants it. | [optional] 
**NotGrantableReason** | Pointer to **string** |  | [optional] 
**Message** | Pointer to **string** |  | [optional] 

## Methods

### NewMcpServerRuntimeToolsResponseToolsItem

`func NewMcpServerRuntimeToolsResponseToolsItem() *McpServerRuntimeToolsResponseToolsItem`

NewMcpServerRuntimeToolsResponseToolsItem instantiates a new McpServerRuntimeToolsResponseToolsItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerRuntimeToolsResponseToolsItemWithDefaults

`func NewMcpServerRuntimeToolsResponseToolsItemWithDefaults() *McpServerRuntimeToolsResponseToolsItem`

NewMcpServerRuntimeToolsResponseToolsItemWithDefaults instantiates a new McpServerRuntimeToolsResponseToolsItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetName

`func (o *McpServerRuntimeToolsResponseToolsItem) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *McpServerRuntimeToolsResponseToolsItem) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *McpServerRuntimeToolsResponseToolsItem) SetName(v string)`

SetName sets Name field to given value.

### HasName

`func (o *McpServerRuntimeToolsResponseToolsItem) HasName() bool`

HasName returns a boolean if a field has been set.

### GetHash

`func (o *McpServerRuntimeToolsResponseToolsItem) GetHash() string`

GetHash returns the Hash field if non-nil, zero value otherwise.

### GetHashOk

`func (o *McpServerRuntimeToolsResponseToolsItem) GetHashOk() (*string, bool)`

GetHashOk returns a tuple with the Hash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetHash

`func (o *McpServerRuntimeToolsResponseToolsItem) SetHash(v string)`

SetHash sets Hash field to given value.

### HasHash

`func (o *McpServerRuntimeToolsResponseToolsItem) HasHash() bool`

HasHash returns a boolean if a field has been set.

### GetApprovedHash

`func (o *McpServerRuntimeToolsResponseToolsItem) GetApprovedHash() string`

GetApprovedHash returns the ApprovedHash field if non-nil, zero value otherwise.

### GetApprovedHashOk

`func (o *McpServerRuntimeToolsResponseToolsItem) GetApprovedHashOk() (*string, bool)`

GetApprovedHashOk returns a tuple with the ApprovedHash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetApprovedHash

`func (o *McpServerRuntimeToolsResponseToolsItem) SetApprovedHash(v string)`

SetApprovedHash sets ApprovedHash field to given value.

### HasApprovedHash

`func (o *McpServerRuntimeToolsResponseToolsItem) HasApprovedHash() bool`

HasApprovedHash returns a boolean if a field has been set.

### SetApprovedHashNil

`func (o *McpServerRuntimeToolsResponseToolsItem) SetApprovedHashNil(b bool)`

 SetApprovedHashNil sets the value for ApprovedHash to be an explicit nil

### UnsetApprovedHash
`func (o *McpServerRuntimeToolsResponseToolsItem) UnsetApprovedHash()`

UnsetApprovedHash ensures that no value is present for ApprovedHash, not even an explicit nil
### GetApproved

`func (o *McpServerRuntimeToolsResponseToolsItem) GetApproved() bool`

GetApproved returns the Approved field if non-nil, zero value otherwise.

### GetApprovedOk

`func (o *McpServerRuntimeToolsResponseToolsItem) GetApprovedOk() (*bool, bool)`

GetApprovedOk returns a tuple with the Approved field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetApproved

`func (o *McpServerRuntimeToolsResponseToolsItem) SetApproved(v bool)`

SetApproved sets Approved field to given value.

### HasApproved

`func (o *McpServerRuntimeToolsResponseToolsItem) HasApproved() bool`

HasApproved returns a boolean if a field has been set.

### GetGrantable

`func (o *McpServerRuntimeToolsResponseToolsItem) GetGrantable() bool`

GetGrantable returns the Grantable field if non-nil, zero value otherwise.

### GetGrantableOk

`func (o *McpServerRuntimeToolsResponseToolsItem) GetGrantableOk() (*bool, bool)`

GetGrantableOk returns a tuple with the Grantable field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetGrantable

`func (o *McpServerRuntimeToolsResponseToolsItem) SetGrantable(v bool)`

SetGrantable sets Grantable field to given value.

### HasGrantable

`func (o *McpServerRuntimeToolsResponseToolsItem) HasGrantable() bool`

HasGrantable returns a boolean if a field has been set.

### GetNotGrantableReason

`func (o *McpServerRuntimeToolsResponseToolsItem) GetNotGrantableReason() string`

GetNotGrantableReason returns the NotGrantableReason field if non-nil, zero value otherwise.

### GetNotGrantableReasonOk

`func (o *McpServerRuntimeToolsResponseToolsItem) GetNotGrantableReasonOk() (*string, bool)`

GetNotGrantableReasonOk returns a tuple with the NotGrantableReason field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetNotGrantableReason

`func (o *McpServerRuntimeToolsResponseToolsItem) SetNotGrantableReason(v string)`

SetNotGrantableReason sets NotGrantableReason field to given value.

### HasNotGrantableReason

`func (o *McpServerRuntimeToolsResponseToolsItem) HasNotGrantableReason() bool`

HasNotGrantableReason returns a boolean if a field has been set.

### GetMessage

`func (o *McpServerRuntimeToolsResponseToolsItem) GetMessage() string`

GetMessage returns the Message field if non-nil, zero value otherwise.

### GetMessageOk

`func (o *McpServerRuntimeToolsResponseToolsItem) GetMessageOk() (*string, bool)`

GetMessageOk returns a tuple with the Message field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMessage

`func (o *McpServerRuntimeToolsResponseToolsItem) SetMessage(v string)`

SetMessage sets Message field to given value.

### HasMessage

`func (o *McpServerRuntimeToolsResponseToolsItem) HasMessage() bool`

HasMessage returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


